const reply = (data, status = 200) => new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store', 'X-Content-Type-Options': 'nosniff' } })
const workflow = 'console-build.yml'
const platforms = ['windows', 'android', 'macos']
export async function handleBuild(request, env, verifyConfig) {
  const url = new URL(request.url)
  try {
    if (!env.BUILD_GITHUB_TOKEN || !/^[\w.-]+\/[\w.-]+$/.test(env.BUILD_REPOSITORY || '')) return reply({ message: '构建服务尚未配置，请联系管理员。' }, 503)
    if (request.headers.get('Origin') && request.headers.get('Origin') !== url.origin) return reply({ message: '不允许跨站调用' }, 403)
    const base = `https://api.github.com/repos/${env.BUILD_REPOSITORY}`
    const api = async (path, options = {}) => {
      const response = await fetch(base + path, { ...options, signal: AbortSignal.timeout(15000), headers: { Authorization: `Bearer ${env.BUILD_GITHUB_TOKEN}`, Accept: 'application/vnd.github+json', 'X-GitHub-Api-Version': '2022-11-28', 'User-Agent': 'Litchi-Build-Console', 'Content-Type': 'application/json', ...options.headers } })
      if (!response.ok) throw new Error(response.status === 403 ? '构建权限不足或额度受限。' : '构建平台请求失败，请稍后再试。')
      return response.status === 204 || (options.method === 'POST' && response.status === 201) ? null : response.json()
    }
    const allPackageJobs = async runId => {
      const jobs = []
      for (let page = 1; ; page++) {
        const batch = await api(`/actions/runs/${runId}/jobs?filter=all&per_page=100&page=${page}`)
        jobs.push(...batch.jobs)
        if (batch.jobs.length < 100) break
      }
      return [...new Map(jobs.filter(j => /^package \((windows|android|macos)\)$/.test(j.name)).sort((a,b) => a.id - b.id).map(j => [j.name,j])).values()]
    }
    if (url.pathname === '/api/builds' && request.method === 'POST') {
      if (!/^https:\/\/[a-z0-9-]+\.r2\.dev\/?$/.test(env.R2_PUBLIC_BASE_URL || '')) return reply({message:'R2 公共下载地址尚未配置，暂不能提交构建。'},503)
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
      if (typeof payload.app_name !== 'string' || !/^[\p{L}\p{N}_ .-]{2,24}$/u.test(payload.app_name) || payload.app_name !== payload.app_name.trim() || !/[\p{L}\p{N}]/u.test(payload.app_name) || /^[.]|[.]$/.test(payload.app_name) || payload.app_name.includes('..') || /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?$/i.test(payload.app_name) || !Number.isSafeInteger(payload.config_version) || payload.config_version < 1) return reply({message:'构建名称仅支持文字、数字、空格、点和连字符，配置版本须为正整数。'},400)
      const recent = await api(`/actions/workflows/${workflow}/runs?event=workflow_dispatch&per_page=100`)
      const same = recent.workflow_runs.find(r => r.display_title === `console:${input.requestId}`)
      if (same) return reply({ requestId: input.requestId, runId: same.id }, 202)
      if (recent.workflow_runs.some(r => ['queued','in_progress','waiting','requested','pending'].includes(r.status))) return reply({message:'已有构建任务运行中，请完成后再提交。'},409)
      await api(`/actions/workflows/${workflow}/dispatches`, { method:'POST', body:JSON.stringify({ref:env.BUILD_REF || 'main', inputs:{request_id:input.requestId, config_url:input.configUrl, public_key:input.publicKey, expected_payload:input.expectedPayload, platforms:JSON.stringify([...new Set(input.platforms)])}}) })
      return reply({requestId:input.requestId},202)
    }
    const retry = url.pathname.match(/^\/api\/builds\/([0-9a-f-]{36})\/retry$/)
    if (retry && request.method === 'POST') {
      const text = await request.text()
      if (text.length > 1024) return reply({message:'重试参数过大。'},413)
      const input = JSON.parse(text)
      if (Object.keys(input).some(k => !['attempt','platform'].includes(k)) || !Number.isSafeInteger(input.attempt) || input.attempt < 1 || (input.platform !== undefined && !platforms.includes(input.platform))) return reply({message:'重试参数无效。'},400)
      const recent = await api(`/actions/workflows/${workflow}/runs?event=workflow_dispatch&per_page=100`)
      const run = recent.workflow_runs.find(r => r.display_title === `console:${retry[1]}`)
      if (!run) return reply({message:'原构建任务不存在，无法重试。'},404)
      if (run.run_attempt > input.attempt) return reply({requestId:retry[1],attempt:run.run_attempt},202)
      if (run.run_attempt !== input.attempt || run.status !== 'completed' || recent.workflow_runs.some(r => r.id !== run.id && r.status !== 'completed')) return reply({message:'已有构建正在运行，请等待任务结束。'},409)
      const jobs = await allPackageJobs(run.id)
      const selected = jobs.filter(j => !input.platform || j.name === `package (${input.platform})`)
      if (!selected.length || (!input.platform && !selected.some(j => j.conclusion !== 'success'))) return reply({message:'没有可重试的失败平台。'},400)
      if (input.platform && selected[0].conclusion === 'success') {
        const upload = selected[0].steps?.find(s => s.name === 'Upload temporary packages to R2 (3 days)')
        const uploaded = Date.parse(upload?.completed_at || '')
        if (!Number.isFinite(uploaded) || Date.now() < uploaded + 3 * 86400000) return reply({message:'此平台已成功且仍在保留期，无需重试。'},400)
      }
      if (input.platform) await api(`/actions/jobs/${selected[0].id}/rerun`, {method:'POST',body:'{}'})
      else await api(`/actions/runs/${run.id}/rerun-failed-jobs`, {method:'POST',body:'{}'})
      return reply({requestId:retry[1],attempt:run.run_attempt + 1},202)
    }
    const match = url.pathname.match(/^\/api\/builds\/([0-9a-f-]{36})(?:\/artifacts\/([0-9]+))?$/)
    if (!match || request.method !== 'GET') return reply({message:'请求不存在'},404)
    const runs = await api(`/actions/workflows/${workflow}/runs?event=workflow_dispatch&per_page=100`)
    const run = runs.workflow_runs.find(r => r.display_title === `console:${match[1]}`)
    if (!run) return reply({status:'pending',conclusion:null,artifacts:[]})
    const latestJobs = await allPackageJobs(run.id)
    const publicBase = (env.R2_PUBLIC_BASE_URL || '').replace(/\/$/, '')
    if (!/^https:\/\/[a-z0-9-]+\.r2\.dev$/.test(publicBase)) return reply({message:'R2 公共下载地址尚未配置。'},503)
    const states = await Promise.all(latestJobs.map(async j => {
      const platform = j.name.match(/\((windows|android|macos)\)/)[1]
      const temporaryUpload = j.steps?.find(s => s.name === 'Upload temporary packages to R2 (3 days)')
      const upload = temporaryUpload || j.steps?.find(s => s.name === 'Upload verified packages to R2')
      const packaging = j.steps?.find(s => s.name === 'Package verified channel')
      const state = {platform, status:j.status, conclusion:j.conclusion, phase:upload?.conclusion === 'failure' ? 'upload_failed' : upload?.status === 'in_progress' ? 'uploading' : packaging?.status === 'in_progress' ? 'building' : j.status === 'completed' ? 'failed' : 'queued', packages:[]}
      if (upload?.conclusion === 'success' || j.status === 'completed') {
        try {
          const prefix = temporaryUpload ? 'console-temp' : 'console'
          const response = await fetch(`${publicBase}/${prefix}/${match[1]}/${platform}/build-manifest.json`, {signal:AbortSignal.timeout(10000),cache:'no-store'})
          if (!response.ok) {
            const uploaded = Date.parse(upload?.completed_at || '')
            if (response.status === 404 && temporaryUpload?.conclusion === 'success' && Number.isFinite(uploaded) && Date.now() >= uploaded + 3 * 86400000) { state.phase = 'expired'; return state }
            throw new Error('manifest unavailable')
          }
          const manifest = await response.json()
          if (manifest.request_id !== match[1] || manifest.platform !== platform || !Array.isArray(manifest.packages) || !manifest.packages.length) throw new Error('manifest mismatch')
          state.packages = manifest.packages.map(p => {
            if (typeof p.filename !== 'string' || p.filename.length > 160 || !/^[\p{L}\p{N}_ .-]+\.(exe|apk|dmg)$/u.test(p.filename) || /^[. ]/.test(p.filename) || p.filename.includes('..') || !Number.isSafeInteger(p.size) || p.size <= 0 || !/^[a-f0-9]{64}$/.test(p.sha256)) throw new Error('invalid package')
            const expiresAt = prefix === 'console-temp' ? p.expires_at : null
            if (prefix === 'console-temp' && !Number.isFinite(Date.parse(expiresAt))) throw new Error('invalid expiry')
            return {name:p.filename,size:p.size,sha256:p.sha256,version:typeof manifest.version === 'string' && /^\d+\.\d+\.\d+$/.test(manifest.version) ? manifest.version : null,expiresAt,url:`${publicBase}/${prefix}/${match[1]}/${platform}/${encodeURIComponent(p.filename)}`}
          })
          state.packages = state.packages.filter(p => !p.expiresAt || Date.now() < Date.parse(p.expiresAt))
          state.phase = state.packages.length ? 'ready' : 'expired'
        } catch { state.phase = j.conclusion === 'success' || upload?.conclusion === 'success' ? 'verifying' : upload?.conclusion === 'failure' ? 'upload_failed' : 'failed' }
      }
      return state
    }))
    // Legacy GitHub artifact downloads are deliberately disabled, not proxied.
    if (match[2]) return reply({message:'下载已迁移到 R2，请使用安装包直链。'},410)
    return reply({runId:run.id,attempt:run.run_attempt,status:run.status,conclusion:run.conclusion,platforms:states,artifacts:states.flatMap(s => s.packages.map((p,i)=>({...p,id:`${s.platform}-${i}`,platform:s.platform})))})
  } catch (error) { return reply({message:error instanceof SyntaxError ? '构建参数不是有效 JSON。' : error.message || '构建请求失败。'},400) }
}
