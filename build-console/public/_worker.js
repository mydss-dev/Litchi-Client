import { handleBuild } from './build-api.js'

class CheckError extends Error {
  constructor(code, message) { super(message); this.code = code }
}
const LIMIT = 1024 * 1024
const json = (data, status = 200) => new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store', 'X-Content-Type-Options': 'nosniff' } })
function publicIPv4(ip) {
  const parts = ip.split('.').map(Number)
  if (parts.length !== 4 || parts.some(n => !Number.isInteger(n) || n < 0 || n > 255)) return false
  const [a, b] = parts
  return !(a === 0 || a === 10 || a === 127 || a >= 224 || a === 169 && b === 254 || a === 172 && b >= 16 && b <= 31 || a === 192 && (b === 168 || b === 0) || a === 100 && b >= 64 && b <= 127 || a === 198 && (b === 18 || b === 19 || b === 51) || a === 203 && b === 0)
}
async function limitedText(response, max) {
  if (!response.body) throw new Error('服务返回空文件')
  const reader = response.body.getReader()
  const decoder = new TextDecoder()
  let size = 0, text = ''
  try {
    while (true) {
      const { done, value } = await reader.read()
      if (done) break
      size += value.byteLength
      if (size > max) throw new Error('文件超过大小限制')
      text += decoder.decode(value, { stream: true })
    }
    return text + decoder.decode()
  } finally { await reader.cancel().catch(() => {}) }
}
async function readFile(raw, signal, redirects = 0) {
  let url
  try { url = new URL(raw) } catch { throw new Error('请填写有效的 HTTPS 文件地址') }
  if (url.protocol !== 'https:' || url.username || url.password || url.port && url.port !== '443') throw new Error('仅支持公开 HTTPS 文件地址')
  const host = url.hostname.toLowerCase().replace(/\.$/, '')
  if (!host.includes('.') || host.includes(':') || /^[\d.]+$/.test(host) || /(?:^|\.)(?:localhost|local|internal|test|invalid)$/.test(host)) throw new Error('不支持内网或特殊网络地址')
  const dns = await fetch(`https://cloudflare-dns.com/dns-query?name=${encodeURIComponent(host)}&type=A`, { headers: { Accept: 'application/dns-json' }, signal })
  if (!dns.ok) throw new Error('域名解析失败')
  const records = await dns.json()
  const addresses = (records.Answer || []).filter(r => r.type === 1)
  if (!addresses.length || addresses.some(r => !publicIPv4(r.data))) throw new Error('域名未解析到支持的公网地址')
  const response = await fetch(url.href, { signal, redirect: 'manual', headers: { Accept: 'application/json' }, cache: 'no-store' })
  if ([301, 302, 303, 307, 308].includes(response.status)) {
    await response.body?.cancel()
    if (redirects >= 3 || !response.headers.get('Location')) throw new Error('文件重定向过多或地址无效')
    return readFile(new URL(response.headers.get('Location'), url).href, signal, redirects + 1)
  }
  if (response.status !== 200) { await response.body?.cancel(); throw new CheckError(response.status === 404 ? 'not_found' : 'http_error', `文件读取失败（HTTP ${response.status}）`) }
  return limitedText(response, LIMIT)
}
function bytes(value) {
  if (typeof value !== 'string' || !/^[A-Za-z0-9_-]+$/.test(value)) throw new Error('签名编码无效')
  return Uint8Array.from(atob(value.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0))
}
export default {
  async fetch(request, env) {
    if (new URL(request.url).pathname.startsWith('/api/builds')) return handleBuild(request, env, async input => {
      const response = await this.fetch(new Request(new URL('/api/check-file', request.url), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ url: input.configUrl, publicKey: input.publicKey, expectedPayload: input.expectedPayload }) }), env)
      const checked = await response.json()
      if (!checked.valid) throw new Error(checked.message || '配置验证失败')
    })
    if (new URL(request.url).pathname !== '/api/check-file') return env.ASSETS.fetch(request)
    if (request.method !== 'POST') return json({ valid: false, message: '仅支持 POST' }, 405)
    if (request.headers.get('Origin') && request.headers.get('Origin') !== new URL(request.url).origin) return json({ valid: false, message: '不允许跨站调用' }, 403)
    const controller = new AbortController()
    const timeout = setTimeout(() => controller.abort(), 10000)
    try {
      let input
      try { input = JSON.parse(await limitedText(request, 128 * 1024)) } catch { throw new Error('检测参数无效或过大') }
      const reading = input?.action === 'read-config'
      if (!input || typeof input.url !== 'string' || input.url.length > 4096 || typeof input.publicKey !== 'string' || !reading && (typeof input.expectedPayload !== 'string' || !input.expectedPayload)) throw new Error('检测参数不完整')
      const text = await readFile(input.url, controller.signal)
      let envelope
      try { envelope = JSON.parse(text) } catch { throw new Error('文件不是有效 JSON') }
      if (!envelope || typeof envelope.payload_b64 !== 'string' || typeof envelope.signature !== 'string') throw new CheckError('invalid_format', '文件缺少签名字段，请上传生成的配置文件')
      const rawKey = bytes(input.publicKey)
      if (rawKey.length !== 32) throw new Error('公钥格式不正确')
      const key = await crypto.subtle.importKey('raw', rawKey, 'Ed25519', false, ['verify'])
      if (!await crypto.subtle.verify('Ed25519', key, bytes(envelope.signature), bytes(envelope.payload_b64))) throw new CheckError('signature_mismatch', '签名与当前密钥不匹配')
      if (!reading && envelope.payload_b64 !== input.expectedPayload) throw new CheckError('content_mismatch', '文件内容与本次生成的配置不一致')
      return json({ valid: true, message: '文件与签名检测通过', ...(reading ? { envelope } : {}) })
    } catch (error) {
      return json({ valid: false, code: controller.signal.aborted ? 'timeout' : error instanceof CheckError ? error.code : 'read_failed', message: controller.signal.aborted ? '文件读取超时' : error instanceof Error ? error.message : '文件读取失败' })
    } finally { clearTimeout(timeout) }
  }
}
