const reply = (data, status = 200) => new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store', 'X-Content-Type-Options': 'nosniff' } })
const workflow = 'console-build.yml'
const platforms = ['windows', 'android', 'macos']
export async function handleBuild(request, env, verifyConfig) {
  const url = new URL(request.url)
  try {
    if (!env.BUILD_GITHUB_TOKEN || !env.BUILD_ACCESS_TOKEN || !/^[\w.-]+\/[\w.-]+$/.test(env.BUILD_REPOSITORY || '')) return reply({ message: '构建服务尚未配置，请联系管理员。' }, 503)
    if (request.headers.get('Origin') && request.headers.get('Origin') !== url.origin) return reply({ message: '不允许跨站调用' }, 403)
    const supplied = request.headers.get('Authorization') || ''
    const digest = async value => new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(value)))
    const [a, b] = await Promise.all([digest(supplied), digest(`Bearer ${env.BUILD_ACCESS_TOKEN}`)])
    if (a.reduce((diff, v, i) => diff | (v ^ b[i]), 0)) return reply({ message: '构建口令不正确。' }, 401)
    const base = `https://api.github.com/repos/${env.BUILD_REPOSITORY}`
    const api = async (path, options = {}) => {
      const response = await fetch(base + path, { ...options, signal: AbortSignal.timeout(15000), headers: { Authorization: `Bearer ${env.BUILD_GITHUB_TOKEN}`, Accept: 'application/vnd.github+json', 'X-GitHub-Api-Version': '2022-11-28', 'User-Agent': 'Litchi-Build-Console', 'Content-Type': 'application/json', ...options.headers } })
      if (!response.ok) throw new Error(response.status === 403 ? '构建权限不足或额度受限。' : '构建平台请求失败，请稍后再试。')
      return response.status === 204 ? null : response.json()
    }
    if (url.pathname === '/api/builds' && request.method === 'POST') {
      const reader = request.body?.getReader()
      if (!reader) return reply({ message: '缺少构建参数' }, 400)
      let size = 0, text = ''; const decoder = new TextDecoder()
      try { while (true) { const {done,value} = await reader.read(); if (done) break; size += value.byteLength; if (size > 128 * 1024) return reply({message:'构建参数过大'},413); text += decoder.decode(value,{stream:true}) } } finally { await reader.cancel().catch(() => {}) }
      const input = JSON.parse(text + decoder.decode())
      if (Object.keys(input).some(k => !['configUrl','publicKey','expectedPayload','platforms','requestId'].includes(k))) return reply({message:'构建参数包含不支持的字段，请勿上传私钥。'},400)
      if (!/^[0-9a-f-]{36}$/.test(input.requestId || '') || typeof input.configUrl !== 'string' || input.configUrl.length > 4096 || !/^[A-Za-z0-9_-]{43}$/.test(input.publicKey || '') || typeof input.expectedPayload !== 'string' || input.expectedPayload.length > 90000 || !Array.isArray(input.platforms) || !input.platforms.length || input.platforms.length > 3 || input.platforms.some(p => !platforms.includes(p))) return reply({message:'构建参数不完整或无效。'},400)
      await verifyConfig(input)
      let payload
      try { payload = JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(input.expectedPayload.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0)))) } catch { return reply({message:'配置内容无效。'},400) }
      if (typeof payload.app_name !== 'string' || !/^[\p{L}\p{N}_ .-]{2,24}$/u.test(payload.app_name) || !Number.isSafeInteger(payload.config_version) || payload.config_version < 1) return reply({message:'构建名称仅支持文字、数字、空格、点和连字符，配置版本须为正整数。'},400)
      const recent = await api(`/actions/workflows/${workflow}/runs?event=workflow_dispatch&per_page=100`)
      const same = recent.workflow_runs.find(r => r.display_title === `console:${input.requestId}`)
      if (same) return reply({ requestId: input.requestId, runId: same.id }, 202)
      if (recent.workflow_runs.some(r => ['queued','in_progress','waiting','requested','pending'].includes(r.status))) return reply({message:'已有构建任务运行中，请完成后再提交。'},409)
      await api(`/actions/workflows/${workflow}/dispatches`, { method:'POST', body:JSON.stringify({ref:env.BUILD_REF || 'main', inputs:{request_id:input.requestId, config_url:input.configUrl, public_key:input.publicKey, expected_payload:input.expectedPayload, platforms:JSON.stringify([...new Set(input.platforms)])}}) })
      return reply({requestId:input.requestId},202)
    }
    const match = url.pathname.match(/^\/api\/builds\/([0-9a-f-]{36})(?:\/artifacts\/([0-9]+))?$/)
    if (!match || request.method !== 'GET') return reply({message:'请求不存在'},404)
    const runs = await api(`/actions/workflows/${workflow}/runs?event=workflow_dispatch&per_page=100`)
    const run = runs.workflow_runs.find(r => r.display_title === `console:${match[1]}`)
    if (!run) return reply({status:'pending',conclusion:null,artifacts:[]})
    const artifacts = await api(`/actions/runs/${run.id}/artifacts?per_page=100`)
    const files = artifacts.artifacts.filter(a => !a.expired && /^console-(windows|android|macos)-/.test(a.name))
    if (match[2]) {
      const artifact = files.find(a => String(a.id) === match[2])
      if (!artifact) return reply({message:'产物不存在或已过期。'},404)
      const redirect = await fetch(`${base}/actions/artifacts/${artifact.id}/zip`, {redirect:'manual',signal:AbortSignal.timeout(15000),headers:{Authorization:`Bearer ${env.BUILD_GITHUB_TOKEN}`,'User-Agent':'Litchi-Build-Console',Accept:'application/vnd.github+json'}})
      const location = redirect.headers.get('Location')
      if (redirect.status !== 302 || !location || new URL(location).protocol !== 'https:') throw new Error('无法获取下载地址。')
      const download = await fetch(location,{signal:AbortSignal.timeout(120000)})
      if (!download.ok) throw new Error('产物下载失败。')
      return new Response(download.body,{headers:{'Content-Type':'application/zip','Content-Disposition':`attachment; filename="${artifact.name}.zip"`,'Cache-Control':'no-store','X-Content-Type-Options':'nosniff'}})
    }
    return reply({runId:run.id,status:run.status,conclusion:run.conclusion,artifacts:files.map(a=>({id:a.id,name:a.name,size:a.size_in_bytes,platform:a.name.split('-')[1]}))})
  } catch (error) { return reply({message:error instanceof SyntaxError ? '构建参数不是有效 JSON。' : error.message || '构建请求失败。'},400) }
}
