import https from 'node:https'
import { lookup } from 'node:dns/promises'
import { isIP } from 'node:net'
import { createPublicKey, verify } from 'node:crypto'

class CheckError extends Error {
  constructor(code, message) { super(message); this.code = code }
}
function publicAddress(address) {
  if (isIP(address) !== 4) return false // Fail closed for IPv6, including mapped IPv4.
  const [a, b] = address.split('.').map(Number)
  return !(a === 0 || a === 10 || a === 127 || a >= 224 || a === 169 && b === 254 || a === 172 && b >= 16 && b <= 31 || a === 192 && (b === 168 || b === 0) || a === 100 && b >= 64 && b <= 127 || a === 198 && (b === 18 || b === 19 || b === 51) || a === 203 && b === 0)
}
export async function readPublicFile(raw, signal, redirects = 0) {
  let url
  try { url = new URL(raw) } catch { throw new CheckError('invalid_url', '请填写有效的 HTTPS 文件地址') }
  if (url.protocol !== 'https:' || url.username || url.password || url.port && url.port !== '443') throw new CheckError('invalid_url', '仅支持公开 HTTPS 文件地址（443端口）')
  const hostname = url.hostname.replace(/^\[|\]$/g, '')
  const records = isIP(hostname) ? [{ address: hostname }] : await lookup(hostname, { all: true, family: 4 })
  if (!records.length || records.some(record => !publicAddress(record.address))) throw new CheckError('blocked_address', '不支持内网、保留地址或当前不支持的网络地址')
  const address = records[0].address
  const response = await new Promise((resolve, reject) => {
    const request = https.get(url, { signal, lookup: (_host, options, done) => options?.all ? done(null, [{ address, family: 4 }]) : done(null, address, 4), headers: { Accept: 'application/json', 'User-Agent': 'Litchi-Config-Checker' } }, resolve)
    request.on('error', reject)
  })
  if ([301, 302, 303, 307, 308].includes(response.statusCode)) {
    response.destroy()
    if (redirects >= 3 || !response.headers.location) throw new CheckError('redirect', '文件重定向过多或地址无效')
    return readPublicFile(new URL(response.headers.location, url).href, signal, redirects + 1)
  }
  if (response.statusCode !== 200) { response.destroy(); throw new CheckError(response.statusCode === 404 ? 'not_found' : 'http_error', `文件读取失败（HTTP ${response.statusCode}）`) }
  const chunks = []
  let size = 0
  for await (const chunk of response) {
    size += chunk.length
    if (size > 1024 * 1024) { response.destroy(); throw new CheckError('too_large', '文件超过 1MB，请上传生成的配置文件') }
    chunks.push(chunk)
  }
  return Buffer.concat(chunks).toString('utf8')
}
function bytes(value) {
  if (typeof value !== 'string' || !/^[A-Za-z0-9_-]+$/.test(value)) throw new CheckError('invalid_format', '文件签名编码无效')
  return Buffer.from(value, 'base64url')
}
export function verifyFile(text, publicKey, expectedPayload) {
  let envelope
  try { envelope = JSON.parse(text) } catch { throw new CheckError('invalid_json', '文件不是有效 JSON') }
  if (!envelope || typeof envelope.payload_b64 !== 'string' || typeof envelope.signature !== 'string') throw new CheckError('invalid_format', '文件缺少签名字段，请上传生成的配置文件')
  const rawKey = bytes(publicKey)
  if (rawKey.length !== 32) throw new CheckError('invalid_key', '公钥格式不正确')
  const key = createPublicKey({ key: Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), rawKey]), format: 'der', type: 'spki' })
  if (!verify(null, bytes(envelope.payload_b64), key, bytes(envelope.signature))) throw new CheckError('signature_mismatch', '签名不匹配，请上传本次生成的文件')
  if (envelope.payload_b64 !== expectedPayload) throw new CheckError('content_mismatch', '文件内容与本次生成的配置不一致')
  return { valid: true, code: 'ok', message: '文件与签名检测通过' }
}
export function fileCheckPlugin() {
  let active = 0
  function install(server) {
    server.middlewares.use('/api/check-file', async (req, res) => {
      res.setHeader('Content-Type', 'application/json; charset=utf-8')
      res.setHeader('Cache-Control', 'no-store')
      res.setHeader('X-Content-Type-Options', 'nosniff')
      const send = (status, result) => { res.statusCode = status; res.end(JSON.stringify(result)) }
      if (req.method !== 'POST') return send(405, { valid: false, message: '仅支持 POST' })
      if (req.headers.origin && req.headers.origin !== `http://${req.headers.host}` && req.headers.origin !== `https://${req.headers.host}`) return send(403, { valid: false, message: '不允许跨站调用' })
      if (active >= 4) return send(429, { valid: false, message: '检测繁忙，请稍后修改地址重新检测' })
      active++
      const controller = new AbortController()
      const timeout = setTimeout(() => controller.abort(), 10000)
      res.on('close', () => controller.abort())
      try {
        let body = ''
        for await (const chunk of req) {
          body += chunk.toString()
          if (Buffer.byteLength(body) > 128 * 1024) throw new CheckError('invalid_request', '检测参数过大')
        }
        let input
        try { input = JSON.parse(body) } catch { throw new CheckError('invalid_request', '检测参数无效') }
        const reading = input?.action === 'read-config'
        if (!input || typeof input.url !== 'string' || input.url.length > 4096 || typeof input.publicKey !== 'string' || !reading && (typeof input.expectedPayload !== 'string' || !input.expectedPayload.length)) throw new CheckError('invalid_request', '检测参数不完整')
        const text = await readPublicFile(input.url, controller.signal)
        if (reading) {
          let envelope
          try { envelope = JSON.parse(text) } catch { throw new CheckError('invalid_json', '文件不是有效 JSON') }
          const checked = verifyFile(text, input.publicKey, envelope?.payload_b64)
          send(200, { ...checked, envelope })
        } else send(200, verifyFile(text, input.publicKey, input.expectedPayload))
      } catch (error) {
        send(200, { valid: false, code: error.code || 'read_failed', message: error instanceof CheckError ? error.message : controller.signal.aborted ? '文件请求超时' : '服务端无法读取文件，请检查域名、证书或访问限制' })
      } finally { clearTimeout(timeout); active-- }
    })
  }
  return { name: 'litchi-file-check', configureServer: install, configurePreviewServer: install }
}
