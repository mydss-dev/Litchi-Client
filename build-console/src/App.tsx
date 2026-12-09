import { useCallback, useEffect, useRef, useState } from 'react'
import type { ReactNode } from 'react'
import { ArrowDownToLine, ArrowLeft, ArrowRight, Check, CircleAlert, CircleCheck, CircleX, Clock3, LoaderCircle, ChevronDown, FileJson, Image, KeyRound, Layers3, LockKeyhole, Monitor, Moon, ShieldCheck, Smartphone, Sun } from 'lucide-react'
import { Popover } from '@base-ui/react/popover'
import { Button } from '@/components/ui/button'
import { Card, CardContent } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Checkbox } from '@/components/ui/checkbox'
import { Switch } from '@/components/ui/switch'
import { Separator } from '@/components/ui/separator'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { BuildJob } from './BuildJob'
import type { Artifact } from './BuildJob'
import { initialConfig, isHttps, normalizeConfig, validateConfig } from './build-config'
import type { BuildConfig, Platform } from './build-config'

type SigningKeys = { publicKey: string; privateKey: string }
type GeneratedFiles = { keys: SigningKeys; configFile: string; backup: string }
function encodeBase64Url(bytes: Uint8Array) {
  return btoa(String.fromCharCode(...bytes)).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '')
}
async function createSigningKeys() {
  const pair = await crypto.subtle.generateKey('Ed25519', true, ['sign', 'verify']) as CryptoKeyPair
  const jwk = await crypto.subtle.exportKey('jwk', pair.privateKey)
  if (!jwk.d) throw new Error('无法导出私钥，请使用支持 Ed25519 的新版浏览器。')
  const publicBytes = new Uint8Array(await crypto.subtle.exportKey('raw', pair.publicKey))
  return { pair, exported: { publicKey: encodeBase64Url(publicBytes), privateKey: jwk.d } }
}
async function signJson(payload: object, pair: CryptoKeyPair) {
  const bytes = new TextEncoder().encode(JSON.stringify(payload))
  const signature = await crypto.subtle.sign('Ed25519', pair.privateKey, bytes)
  if (!await crypto.subtle.verify('Ed25519', pair.publicKey, signature, bytes)) throw new Error('签名自检失败，未生成文件。')
  return JSON.stringify({ payload_b64: encodeBase64Url(bytes), signature: encodeBase64Url(new Uint8Array(signature)) }, null, 2)
}
function downloadJson(name: string, content: string) {
  const url = URL.createObjectURL(new Blob([content], { type: 'application/json;charset=utf-8' }))
  const anchor = document.createElement('a')
  anchor.href = url
  anchor.download = name
  anchor.click()
  window.setTimeout(() => URL.revokeObjectURL(url), 1000)
}
const platforms: { id: Platform; name: string; ext: string; icon: typeof Monitor }[] = [
  { id: 'windows', name: 'Windows', ext: '.exe', icon: Monitor },
  { id: 'android', name: 'Android', ext: '.apk', icon: Smartphone },
  { id: 'macos', name: 'macOS', ext: '.dmg', icon: Monitor },
]
function ApiProbe({ base, prefix }: { base: string; prefix: string }) {
  const [state, setState] = useState<'idle' | 'loading' | 'success' | 'error'>('idle')
  const [details, setDetails] = useState(false)
  const [message, setMessage] = useState('')
  const controller = useRef<AbortController | null>(null)
  const normalizedPrefix = prefix.trim().replace(/^([^/])/, '/$1').replace(/\/+$/, '')
  const endpoint = `${base.trim().replace(/\/+$/, '')}${normalizedPrefix}/guest/comm/config`
  useEffect(() => () => controller.current?.abort(), [])
  const probe = useCallback(async () => {
    controller.current?.abort()
    const request = new AbortController()
    controller.current = request
    setDetails(false)
    setState('loading')
    setMessage('')
    let timedOut = false
    const timeout = window.setTimeout(() => { timedOut = true; request.abort() }, 10000)
    try {
      const response = await fetch(endpoint, { method: 'GET', headers: { Accept: 'application/json' }, credentials: 'omit', referrerPolicy: 'no-referrer', cache: 'no-store', signal: request.signal })
      if (!response.ok) throw new Error(response.status === 404 ? '接口不存在（404），请检查 API 地址和路径前缀。' : `HTTP ${response.status}，请检查接口地址、路径或访问限制。`)
      const body = await response.text()
      if (body.length > 1024 * 1024) throw new Error('响应过大，不符合公开配置接口预期。')
      let json: Record<string, unknown>
      try { json = JSON.parse(body) } catch { throw new Error('返回的不是 JSON，可能是网站首页或防护页面，请检查路径。') }
      if (!json || typeof json !== 'object' || Array.isArray(json)) throw new Error('响应不是配置对象，请检查路径。')
      if (json.code != null && json.code !== 0 || json.status === false || json.status === 'fail') throw new Error('接口返回业务错误，请检查 API 地址、路径或服务状态。')
      const data = json.data
      const fields = ['is_email_verify', 'isEmailVerify', 'email_verify', 'emailVerifyRequired', 'email_whitelist_suffix', 'emailWhitelistSuffix', 'email_suffixes', 'emailSuffixes', 'stop_register', 'stopRegister', 'is_register', 'isRegister', 'register_enabled', 'registerEnabled']
      if (!data || typeof data !== 'object' || Array.isArray(data) || !fields.some(key => Object.hasOwn(data, key))) throw new Error('未返回客户端需要的公开配置字段，请检查面板类型和路径前缀。')
      if (request.signal.aborted) return
      setState('success')
      setMessage('公开配置接口可用。')
    } catch (error) {
      if (request.signal.aborted && !timedOut) return
      setState('error')
      setMessage(timedOut ? '请求超时，请检查 API 地址、路径及服务是否可访问。' : error instanceof TypeError ? '浏览器无法读取响应，可能是跨域、网络或证书限制，尚不能确定接口不可用。请核对地址与路径。' : error instanceof Error ? error.message : '检测失败，请检查 API 地址和路径。')
    } finally { window.clearTimeout(timeout) }
  }, [endpoint])
  useEffect(() => {
    if (!isHttps(base.trim())) return
    const timer = window.setTimeout(() => { void probe() }, 900)
    return () => { window.clearTimeout(timer); controller.current?.abort() }
  }, [base, probe])
  const label = state === 'loading' ? '检测中' : state === 'success' ? '公开配置接口可用' : state === 'error' ? message : '等待检测'
  return <div className="api-probe-auto">{isHttps(base.trim()) && <Popover.Root open={details} onOpenChange={setDetails}><Popover.Trigger openOnHover delay={150} closeDelay={120} type="button" className={`api-inline-status api-status-${state}`} aria-label={state === 'error' ? '检测失败，查看原因' : label}><span role="status" aria-label={label}>{state === 'loading' ? <LoaderCircle size={17} className="api-status-spinner" /> : state === 'success' ? <CircleCheck size={17} /> : state === 'error' ? <CircleX size={17} /> : <Clock3 size={17} />}</span></Popover.Trigger><Popover.Portal><Popover.Positioner side="bottom" align="end" sideOffset={8} collisionPadding={12} className="api-error-positioner"><Popover.Popup className="api-error-popup"><Popover.Title className="api-error-title">{state === 'error' ? '接口检测失败' : label}</Popover.Title>{state === 'error' && <><Popover.Description className="api-error-message">{message}</Popover.Description><code>{endpoint}</code></>}</Popover.Popup></Popover.Positioner></Popover.Portal></Popover.Root>}</div>
}
type ProbeState = 'idle' | 'loading' | 'success' | 'error'
function ProbeStatus({ state, message, endpoint }: { state: ProbeState; message: string; endpoint?: string }) {
  return <Popover.Root><Popover.Trigger openOnHover delay={150} closeDelay={120} type="button" className={`api-inline-status api-status-${state}`} aria-label={message}><span role="status" aria-label={message}>{state === 'loading' ? <LoaderCircle size={17} className="api-status-spinner" /> : state === 'success' ? <CircleCheck size={17} /> : state === 'error' ? <CircleX size={17} /> : <Clock3 size={17} />}</span></Popover.Trigger><Popover.Portal><Popover.Positioner side="bottom" align="end" sideOffset={8} collisionPadding={12} className="api-error-positioner"><Popover.Popup className="api-error-popup"><Popover.Title className="api-error-title">{message}</Popover.Title>{endpoint && <code>{endpoint}</code>}</Popover.Popup></Popover.Positioner></Popover.Portal></Popover.Root>
}
function SignedFileProbe({ url, expected, publicKey, requiredUrl, onResult, onComplete, delivery = false }: { url: string; expected: string; publicKey: string; requiredUrl?: string; onResult: (valid: boolean) => void; onComplete?: () => void; delivery?: boolean }) {
  const [state, setState] = useState<ProbeState | 'waiting'>('idle')
  const [message, setMessage] = useState('等待填写文件地址')
  const report = useRef(onResult)
  const complete = useRef(onComplete)
  useEffect(() => { report.current = onResult; complete.current = onComplete }, [onResult, onComplete])
  useEffect(() => {
    let request = new AbortController()
    let timeout: number | undefined
    let stopped = false
    const check = async () => {
      if (stopped) return
      request = new AbortController()
      report.current(false)
      if (!url.trim()) { setState('idle'); setMessage('等待填写文件地址'); return }
      if (!isHttps(url.trim())) { setState('error'); setMessage('请填写 HTTPS 文件直链'); return }
      if (requiredUrl !== undefined && url.trim() !== requiredUrl) { setState('error'); setMessage(requiredUrl ? `更新文件需放在：${requiredUrl}` : '请先填写配置文件地址'); return }
      setState('loading'); setMessage(delivery ? '正在检测新配置是否生效……' : '正在检测文件')
      timeout = window.setTimeout(() => request.abort(), 10000)
      try {
        const response = await fetch('/api/check-file', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ url: url.trim(), publicKey, expectedPayload: JSON.parse(expected).payload_b64 }), signal: request.signal, credentials: 'omit', cache: 'no-store' })
        if (!response.ok) throw new Error(`检测服务暂不可用（HTTP ${response.status}）`)
        let checked: { valid: boolean; message: string; code?: string }
        try { checked = await response.json() } catch { throw new Error('检测服务返回异常，暂时无法验证文件') }
        if (stopped || request.signal.aborted) return
        if (!checked.valid) {
          if (delivery && (checked.code === 'content_mismatch' || checked.code === 'not_found')) {
            setState('waiting'); setMessage(checked.code === 'content_mismatch' ? '仍是原配置，等待上传新配置' : '文件尚未上传，等待新配置')
            return
          }
          throw new Error(checked.message || '文件检测失败')
        }
        setState('success'); setMessage(delivery ? '新配置已生效' : '文件与签名检测通过'); report.current(true)
      } catch (error) {
        if (stopped) return
        setState('error'); setMessage(request.signal.aborted ? '文件请求超时' : error instanceof TypeError ? '无法连接检测服务，尚未验证文件' : error instanceof Error ? error.message : '文件检测失败')
      } finally {
        window.clearTimeout(timeout)
        if (!stopped) complete.current?.()
      }
    }
    const timer = window.setTimeout(() => void check(), delivery ? 0 : 900)
    return () => { stopped = true; window.clearTimeout(timer); window.clearTimeout(timeout); request.abort() }
  }, [url, expected, publicKey, requiredUrl, delivery])
  if (delivery) return <div className={`config-check-result is-${state}`} role="status" aria-live="polite">{state === 'loading' ? <LoaderCircle size={20} className="api-status-spinner" /> : state === 'success' ? <CircleCheck size={20} /> : state === 'error' ? <CircleX size={20} /> : <Clock3 size={20} />}<div><strong>{state === 'idle' ? '正在检测新配置是否生效……' : message}</strong></div></div>
  return <ProbeStatus state={state === 'waiting' ? 'idle' : state} message={message} endpoint={state === 'error' ? url : undefined} />
}
function IconPreview({ url, children }: { url: string; children: ReactNode }) {
  const [source, setSource] = useState('')
  const [status, setStatus] = useState<ProbeState>('idle')
  useEffect(() => {
    const timer = window.setTimeout(() => {
      setSource(isHttps(url.trim()) ? url.trim() : '')
      setStatus(!url.trim() ? 'idle' : isHttps(url.trim()) ? 'loading' : 'error')
    }, 600)
    return () => window.clearTimeout(timer)
  }, [url])
  const message = status === 'success' ? '图片加载成功' : status === 'error' ? '图片加载失败，请检查 HTTPS 图片直链' : status === 'loading' ? '图片加载中' : '等待填写图片地址'
  return <div className="icon-preview-compact"><div className="icon-preview-row"><span className="simple-image-slot" aria-busy={status === 'loading'}>{source && status !== 'error' ? <img key={source} src={source} alt="图片预览" referrerPolicy="no-referrer" onLoad={() => setStatus('success')} onError={() => setStatus('error')} /> : <Image size={21} />}</span><div className="api-address-item image-input-control">{children}{url.trim() && <ProbeStatus state={status} message={message} />}</div></div></div>
}
function Field({ id, label, hint, error, optional, children }: { id: string; label: string; hint?: string; error?: string; optional?: boolean; children: ReactNode }) {
  return <div className="simple-field"><Label htmlFor={id}>{label}{optional && <span>选填</span>}</Label>{children}{error ? <p id={`${id}-error`} className="simple-error" role="alert">{error}</p> : hint ? <p id={`${id}-hint`} className="simple-hint">{hint}</p> : null}</div>
}
function UpdateSetup({ keys, targets, configUrl, artifacts }: { keys: SigningKeys; targets: Platform[]; configUrl: string; artifacts: Artifact[] }) {
  const [versionInput, setVersion] = useState('')
  const buildVersions = [...new Set(artifacts.map(a => a.version).filter((v): v is string => !!v))]
  const builtVersion = buildVersions.length === 1 ? buildVersions[0] : ''
  const version = builtVersion || versionInput
  const [urls, setUrls] = useState<Record<string, string>>({})
  const [hashes, setHashes] = useState<Record<string, string>>({})
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [file, setFile] = useState('')
  const [valid, setValid] = useState(false)
  async function generate() {
    setBusy(true); setError(''); setFile(''); setValid(false)
    try {
      if (buildVersions.length > 1) throw new Error('本次构建的平台版本不一致，请重新构建，不能混合发布。')
      if (!/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(version.trim())) throw new Error('请填写安装包的实际版本号')
      for (const id of targets) {
        if (!isHttps((urls[id] || '').trim())) throw new Error(`请填写 ${id} 的 HTTPS 下载链接`)
        if (!/^[a-fA-F0-9]{64}$/.test((hashes[id] || '').trim())) throw new Error(`请填写 ${id} 安装包的 SHA256`)
      }
      const pub = await crypto.subtle.importKey('jwk', { kty: 'OKP', crv: 'Ed25519', x: keys.publicKey, ext: true }, 'Ed25519', false, ['verify'])
      const priv = await crypto.subtle.importKey('jwk', { kty: 'OKP', crv: 'Ed25519', x: keys.publicKey, d: keys.privateKey, ext: true }, 'Ed25519', false, ['sign'])
      const signed = await signJson({ update_version: version.trim(), update_download_url: Object.fromEntries(targets.map(id => [id, urls[id].trim()])), update_sha256: Object.fromEntries(targets.map(id => [id, hashes[id].trim().toLowerCase()])), update_changelog: '' }, { publicKey: pub, privateKey: priv })
      setFile(signed); downloadJson('update.json', signed)
    } catch (e) { setError(e instanceof Error ? e.message : '生成失败') } finally { setBusy(false) }
  }
  function changed() { setFile(''); setValid(false); setError(''); setCheckUpdate(false) }
  const requiredUrl = isHttps(configUrl) ? new URL('update.json', configUrl).href : ''
  const [checkUpdate, setCheckUpdate] = useState(false)
  return <Card className="simple-form-card update-setup-card"><CardContent><div className="wizard-heading"><h2>生成更新配置</h2><p>填写所选平台的安装包链接，签名后上传 update.json。</p></div><p className="simple-hint">先下载本次安装包，上传到你自己的服务器或 R2，再填写下方长期有效的 HTTPS 下载链接。本站构建下载地址不应作为长期更新地址。</p><details className="build-download-notes"><summary>如何上传并取得下载链接？</summary><p>自己的服务器：上传到 HTTPS 站点的静态文件目录，取得无需登录、可直接下载文件的链接，不要填写后台地址或分享页面。</p><p>自己的 R2：将安装包上传到自己的存储桶，使用已配置的公开访问域名取得文件直链。请使用长期维护的地址，不要使用 S3 接口地址或带有效期的临时签名链接。</p><p>安装包内容不得修改或重新打包，否则需重新计算 SHA-256。生成更新配置后，还需上传 update.json 才能发布更新信息。</p></details><p className="simple-hint">请填写实际安装包版本、下载链接与 SHA256；构建完成不会自动发布客户端更新。</p><Field id="setup-version" label="安装包版本"><Input id="setup-version" value={version} readOnly={!!builtVersion} placeholder="1.2.3" onChange={e => { changed(); setVersion(e.target.value) }} /></Field>{platforms.filter(p => targets.includes(p.id)).map(p => <div key={p.id} className="release-platform"><h3>{p.name}</h3>{artifacts.some(a => a.platform === p.id) && <div className="release-hash-helper"><Button variant="ghost" size="sm" onClick={() => { const artifact = artifacts.find(a => a.platform === p.id); if (artifact) { changed(); setHashes(v => ({ ...v, [p.id]: artifact.sha256 })) } }}>填入本次构建校验值</Button><p className="simple-hint">仅适用于本次构建的原始安装包，修改或重新打包后需重新计算。</p></div>}<Field id={`setup-url-${p.id}`} label="长期下载链接"><Input id={`setup-url-${p.id}`} value={urls[p.id] || ''} placeholder={`https://example.com/client${p.ext}`} onChange={e => { changed(); setUrls(v => ({ ...v, [p.id]: e.target.value })) }} /></Field><Field id={`setup-hash-${p.id}`} label="SHA-256"><Input id={`setup-hash-${p.id}`} value={hashes[p.id] || ''} placeholder="安装包的64位 SHA256" onChange={e => { changed(); setHashes(v => ({ ...v, [p.id]: e.target.value })) }} /></Field></div>)}{error && <p className="simple-error" role="alert">{error}</p>}<Button disabled={busy} className="wizard-full-button" onClick={() => void generate()}>{busy ? '签名中…' : '生成并下载 update.json'}</Button>{file && <><Field id="setup-upload" label="更新配置上传地址"><div className="config-read-control"><Input id="setup-upload" value={requiredUrl} readOnly /><Button variant="outline" onClick={() => { void navigator.clipboard.writeText(requiredUrl).catch(() => setError('复制失败，请手动选择地址复制。')) }}>复制地址</Button></div></Field><p className="simple-hint">将生成的 update.json 上传到此地址；已有文件时覆盖替换。安装包可存放在其他域名或目录。</p><Button variant="outline" onClick={() => { setValid(false); setCheckUpdate(false); requestAnimationFrame(() => setCheckUpdate(true)) }}>检查更新配置是否生效</Button>{checkUpdate && <SignedFileProbe key={`${requiredUrl}|${file}`} url={requiredUrl} expected={file} publicKey={keys.publicKey} requiredUrl={requiredUrl} onResult={setValid} delivery />}</>}{valid && <p className="simple-hint" role="status">更新配置检测通过</p>}</CardContent></Card>
}
function UpgradePage({ active }: { active: boolean }) {
  const [step, setStep] = useState(0)
  const motionRef = useRef<HTMLDivElement>(null)
  const previousStep = useRef(step)
  useEffect(() => {
    const previous = previousStep.current
    previousStep.current = step
    if (previous === step) return
    motionRef.current?.focus({ preventScroll: true })
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    const animation = motionRef.current?.animate([
      { opacity: 0, transform: `translateX(${step > previous ? 8 : -8}px)` },
      { opacity: 1, transform: 'translateX(0)' },
    ], { duration: 220, easing: 'cubic-bezier(.16,1,.3,1)' })
    return () => animation?.cancel()
  }, [step])
  const [signedFile, setSignedFile] = useState('')
  const [downloadedConfig, setDownloadedConfig] = useState(false)
  const [checkAttempt, setCheckAttempt] = useState(0)
  const [checkingConfig, setCheckingConfig] = useState(false)
  useEffect(() => {
    if (!active || step !== 2) { setCheckAttempt(0); setCheckingConfig(false) }
  }, [active, step])
  const [configUrl, setConfigUrl] = useState('')
  const [valid, setValid] = useState(false)
  const operation = useRef(0)
  const [pair, setPair] = useState<CryptoKeyPair | null>(null)
  const [publicKey, setPublicKey] = useState('')
  const [importedKeys, setImportedKeys] = useState<SigningKeys | null>(null)
  const [showPrivate, setShowPrivate] = useState(false)
  const [loadingKeys, setLoadingKeys] = useState(false)
  const keyImportOperation = useRef(0)
  const [payload, setPayload] = useState<Record<string, unknown> | null>(null)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [busy, setBusy] = useState(false)
  const decode = (v: string) => Uint8Array.from(atob(v.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0))
  async function loadKeys(file?: File) {
    if (!file) return
    invalidate()
    const currentImport = ++keyImportOperation.current
    setLoadingKeys(true); setImportedKeys(null); setShowPrivate(false)
    setPair(null); setPublicKey(''); setPayload(null); setError(''); setNotice('')
    try {
      if (file.size > 16384) throw new Error('密钥备份文件过大')
      const keys = JSON.parse(await file.text())
      if (typeof keys.publicKey !== 'string' || typeof keys.privateKey !== 'string' || decode(keys.publicKey).length !== 32 || decode(keys.privateKey).length !== 32) throw new Error('请选择原来的密钥备份文件')
      const privateKey = await crypto.subtle.importKey('jwk', { kty: 'OKP', crv: 'Ed25519', x: keys.publicKey, d: keys.privateKey, ext: true }, 'Ed25519', false, ['sign'])
      const pub = await crypto.subtle.importKey('raw', decode(keys.publicKey), 'Ed25519', false, ['verify'])
      const imported = { privateKey, publicKey: pub }
      await signJson({ check: true }, imported)
      if (currentImport !== keyImportOperation.current) return
      setPair(imported); setPublicKey(keys.publicKey); setImportedKeys({ publicKey: keys.publicKey, privateKey: keys.privateKey })
    } catch { if (currentImport === keyImportOperation.current) setError('无法载入密钥，请选择有效且匹配的原始密钥备份') }
    finally { if (currentImport === keyImportOperation.current) setLoadingKeys(false) }
  }
  const [reading, setReading] = useState(false)
  const readRequest = useRef<AbortController | null>(null)
  useEffect(() => () => readRequest.current?.abort(), [])
  async function loadConfig() {
    if (readRequest.current) return
    if (!pair) { setError('请先导入并校验原密钥备份，再读取配置。'); return }
    if (!isHttps(configUrl.trim())) { setError('请填写有效的 HTTPS 配置文件直链。'); return }
    invalidate()
    const currentOperation = operation.current
    const request = new AbortController()
    readRequest.current = request
    const timeout = setTimeout(() => request.abort(), 10000)
    setReading(true); setPayload(null); setError(''); setNotice('')
    try {
      const response = await fetch('/api/check-file', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ action: 'read-config', url: configUrl.trim(), publicKey }), signal: request.signal, credentials: 'omit', cache: 'no-store' })
      if (!response.ok) throw new Error(`配置读取服务暂不可用（HTTP ${response.status}）`)
      let result
      try { result = await response.json() } catch { throw new Error('配置读取服务返回异常，暂时无法读取配置') }
      if (!result?.valid) throw new Error(result?.message || '配置读取失败')
      const envelope = result.envelope
      if (!await crypto.subtle.verify('Ed25519', pair.publicKey, decode(envelope.signature), decode(envelope.payload_b64))) throw new Error('原配置签名与密钥不匹配')
      const data = JSON.parse(new TextDecoder().decode(decode(envelope.payload_b64)))
      if (!data || typeof data !== 'object' || Array.isArray(data) || !Array.isArray(data.api_base_list)) throw new Error('不是有效的客户端配置')
      if (!Number.isSafeInteger(data.config_version) || data.config_version < 0 || data.config_version >= Number.MAX_SAFE_INTEGER) throw new Error('原配置版本无效')
      if (currentOperation !== operation.current) return
      setPayload({ ...data, config_version: data.config_version + 1 })
      setNotice(`已读取 config.json（应用名：${String(data.app_name || '未填写')}），签名校验通过，可前往下一步。`)
    } catch (e) { if (currentOperation === operation.current) setError(request.signal.aborted ? '配置读取超时，请检查文件可访问性后重试。' : e instanceof TypeError ? '无法连接配置读取服务，请检查网络后重试；尚未确认远端文件状态。' : e instanceof Error ? e.message : '配置读取失败') }
    finally { clearTimeout(timeout); if (readRequest.current === request) { readRequest.current = null; setReading(false) } }
  }
  async function publish() {
    setError(''); setNotice(''); setBusy(true)
    try {
      if (!pair) throw new Error('请先载入原密钥备份')
      if (!payload) throw new Error('请先读取原配置')
      if (!String(payload.app_name || '').trim() || !(payload.api_base_list as string[]).some(isHttps) || !(payload.api_base_list as string[]).every(isHttps)) throw new Error('请填写应用名称及有效的 HTTPS API 地址')
      if (!isHttps(String(payload.logo_url || '')) || payload.avatar_url && !isHttps(String(payload.avatar_url))) throw new Error('图标和头像需使用 HTTPS 图片地址')
      const currentOperation = operation.current
      const signed = await signJson(payload, pair)
      if (currentOperation !== operation.current) return
      setSignedFile(signed); setDownloadedConfig(false); setCheckAttempt(0); setCheckingConfig(false); setValid(false); setStep(2)
      setNotice('')
    } catch (e) { setError(e instanceof Error ? e.message : '签名失败') } finally { setBusy(false) }
  }
  function invalidate() { operation.current++; readRequest.current?.abort(); setSignedFile(''); setCheckingConfig(false); setValid(false) }
  function change(key: string, value: unknown) { invalidate(); setPayload(p => p ? { ...p, [key]: value } : p); setError(''); setNotice('') }
  return <><div className="simple-title"><h1>更新配置</h1><p>沿用原密钥，修改并发布新的客户端配置。</p></div>
    <nav className="wizard-nav" aria-label="配置更新步骤"><ol>{['导入与读取', '修改配置', '下载与检测'].map((title, i) => { const completed = i === 0 ? !!pair && !!payload : i === 1 ? !!signedFile : valid; const reachable = i === 0 || i === 1 && !!pair && !!payload || i === 2 && !!signedFile; return <li key={title} className={i === step ? 'is-current' : completed ? 'is-complete' : ''}><button type="button" aria-current={step === i ? 'step' : undefined} disabled={!reachable} onClick={() => setStep(i)}><span>{completed && i !== step ? <Check size={15} /> : i + 1}</span><strong>{title}</strong></button></li> })}</ol></nav>
    <div ref={motionRef} tabIndex={-1} role="region" aria-label={`更新配置：${['导入与读取', '修改配置', '下载与检测'][step]}`} className="upgrade-layout"><Card className="simple-form-card"><CardContent>
    {step === 0 && <>
    <div className="upgrade-import-grid"><section aria-label="导入签名密钥"><h2 className="upgrade-section-title">签名密钥</h2>
    {!pair && <Field id="upgrade-key" label="原密钥备份"><Input id="upgrade-key" type="file" accept=".json,application/json" disabled={loadingKeys} onChange={e => { void loadKeys(e.target.files?.[0]); e.target.value = '' }} /></Field>}
    {loadingKeys && <p className="simple-hint" role="status">正在校验原密钥…</p>}
    {importedKeys && <><div className="wizard-key-groups"><section className="wizard-key-group"><h3>签名密钥<span>已就绪</span></h3><div className="wizard-key-row"><span>公钥</span><code>{importedKeys.publicKey}</code></div><div className="wizard-key-row"><span>私钥</span><code>{showPrivate ? importedKeys.privateKey : '••••••••••••••••••••••••'}</code></div></section></div><div className="key-import-actions"><Button variant="outline" onClick={() => setShowPrivate(v => !v)}>{showPrivate ? '隐藏私钥' : '显示私钥'}</Button><Button variant="ghost" onClick={() => { keyImportOperation.current++; invalidate(); setPair(null); setPublicKey(''); setImportedKeys(null); setShowPrivate(false); setPayload(null); setError(''); setNotice('') }}>更换密钥</Button></div></>}
    <p className="simple-hint">私钥仅在本页内存中使用，不上传；刷新或关闭页面即清除。</p>
    </section><section aria-label="读取公开配置"><h2 className="upgrade-section-title">读取配置</h2>
    <Field id="upgrade-config" label="配置地址"><div className="config-read-control"><Input id="upgrade-config" type="url" value={configUrl} placeholder="https://example.com/config.json" onChange={e => { invalidate(); setConfigUrl(e.target.value); setPayload(null); setError(''); setNotice('') }} /><Button disabled={!pair || reading || !isHttps(configUrl.trim())} onClick={() => void loadConfig()}>{reading && <LoaderCircle size={16} className="api-status-spinner" />}{reading ? '读取中…' : '读取配置'}</Button></div></Field>
    <div className="upgrade-feedback" aria-busy={reading}>{reading ? <p className="config-check-result" role="status"><LoaderCircle size={17} className="api-status-spinner" />正在读取文件并校验签名…</p> : error ? <p className="simple-error" role="alert">{error}</p> : notice ? <p className="config-check-result is-success" role="status"><CircleCheck size={17} />{notice}</p> : <p className="simple-hint">{!pair ? '先在左侧导入原密钥备份，再读取配置。' : !isHttps(configUrl.trim()) ? '填写配置文件的 HTTPS 直链后点击读取。' : '地址已填写，点击“读取配置”获取并验证文件。'}</p>}</div>
    </section></div>
    <div className="wizard-actions"><span /><Button disabled={!pair || !payload || reading} onClick={() => setStep(1)}>下一步：修改配置<ArrowRight size={15} /></Button></div>
    </>}
    {step === 1 && <>
    {payload && <><Field id="edit-name" label="应用名称"><Input id="edit-name" value={String(payload.app_name || '')} onChange={e => change('app_name', e.target.value)} /></Field>
    <Field id="edit-logo" label="应用图标"><IconPreview url={String(payload.logo_url || '')}><Input id="edit-logo" value={String(payload.logo_url || '')} onChange={e => change('logo_url', e.target.value)} /></IconPreview></Field>
    <Field id="edit-api" label="API 地址"><textarea id="edit-api" rows={2} className="upgrade-textarea" value={(payload.api_base_list as string[]).join('\n')} onChange={e => change('api_base_list', e.target.value.split('\n'))} placeholder="每行一个 HTTPS 地址" /></Field>
    <details className="simple-more"><summary><ChevronDown size={15} /><span>高级设置</span></summary><div className="simple-more-content upgrade-advanced-grid">
    <Field id="edit-panel" label="面板类型"><select id="edit-panel" className="upgrade-textarea" value={String(payload.panel_type)} onChange={e => change('panel_type', e.target.value)}><option value="xiao_v2board">Xiao-V2Board</option><option value="v2board">V2Board</option><option value="xboard">Xboard</option></select></Field>
    <Field id="edit-prefix" label="API 路径"><Input id="edit-prefix" value={String(payload.api_prefix || '')} onChange={e => change('api_prefix', e.target.value)} /></Field>
    <Field id="edit-avatar" label="头像地址" optional><IconPreview url={String(payload.avatar_url || '')}><Input id="edit-avatar" value={String(payload.avatar_url || '')} onChange={e => change('avatar_url', e.target.value)} /></IconPreview></Field>
    <Field id="edit-invite" label="邀请地址" optional><Input id="edit-invite" value={String(payload.invite_url_base || '')} onChange={e => change('invite_url_base', e.target.value)} /></Field>
    </div></details></>}
    <div className="wizard-actions"><Button variant="ghost" onClick={() => setStep(0)}><ArrowLeft size={15} />返回上一步</Button><Button disabled={!pair || busy || !payload} onClick={() => void publish()}>{busy ? '签名中…' : '下一步：下载与检测'}<ArrowRight size={16} /></Button></div>
    </>}
    {step === 2 && <>
      <section className="upgrade-delivery-section" aria-label="下载并覆盖上传"><h2 className="upgrade-section-title">1. 下载新配置</h2><div className="wizard-file"><FileJson size={20} /><div><strong>config.json</strong><p>配置版本 {String(payload?.config_version || '')}</p></div><Button disabled={!signedFile} onClick={() => { downloadJson('config.json', signedFile); setDownloadedConfig(true) }}><ArrowDownToLine size={15} />{downloadedConfig ? '再次下载' : '下载新配置'}</Button></div><p className="simple-hint">2. 将下载的文件覆盖上传至下方原配置地址，保持域名和路径不变。不要先删除线上文件，以免中断客户端读取。</p></section>
      <section className="upgrade-delivery-section" aria-label="检测配置是否生效"><h2 className="upgrade-section-title">3. 检测生效</h2><Field id="upgrade-upload" label="原配置地址（不可更换）"><Input id="upgrade-upload" type="url" value={configUrl.trim()} readOnly /></Field><div className="upgrade-check-action"><Button disabled={!downloadedConfig || checkingConfig} onClick={() => { setValid(false); setCheckingConfig(true); setCheckAttempt(v => v + 1) }}>{checkingConfig && <LoaderCircle size={16} className="api-status-spinner" />}{checkingConfig ? '检测中…' : '检查是否生效'}</Button><p className="simple-hint">{downloadedConfig ? '上传覆盖后点击检测；内容未更新时，请检查原路径和缓存。' : '请先下载新配置，再覆盖上传并检测。'}</p></div><div className="upgrade-check-feedback" aria-busy={checkingConfig}>{checkAttempt > 0 && active ? <SignedFileProbe key={`${configUrl}|${signedFile}|${checkAttempt}`} url={configUrl} expected={signedFile} publicKey={publicKey} onResult={setValid} onComplete={() => setCheckingConfig(false)} delivery /> : <div className={`config-check-result${valid ? ' is-success' : ''}`} role="status">{valid ? <CircleCheck size={17} /> : <Clock3 size={17} />}<span>{valid ? '已检测到最新配置' : '未检测：等待下载并覆盖上传新配置'}</span></div>}</div></section>
      <div className="wizard-actions"><Button variant="ghost" onClick={() => { setStep(1); setValid(false); setCheckingConfig(false); setCheckAttempt(0) }}><ArrowLeft size={15} />返回修改</Button></div>
    </>}
    {step !== 0 && <div className="upgrade-feedback">{error && <p className="simple-error" role="alert">{error}</p>}{notice && <p className="simple-hint" role="status">{notice}</p>}</div>}
  </CardContent></Card></div></>
}
export default function App() {
  const [page, setPage] = useState('build')
  const [config, setConfig] = useState<BuildConfig>(structuredClone(initialConfig))
  const [errors, setErrors] = useState<Record<string, string>>({})
  const [dark, setDark] = useState(() => matchMedia('(prefers-color-scheme: dark)').matches)
  const [advanced, setAdvanced] = useState(false)
  const [result, setResult] = useState<BuildConfig | null>(null)
  const [step, setStep] = useState(0)
  const [configUrl, setConfigUrl] = useState('')
  const [keyMode, setKeyMode] = useState<'new' | 'existing'>('new')
  const keyOperation = useRef(0)
  const [generated, setGenerated] = useState<GeneratedFiles | null>(null)
  const [generating, setGenerating] = useState(false)
  const [generationError, setGenerationError] = useState('')
  const [downloaded, setDownloaded] = useState<string[]>([])
  const [savedKeys, setSavedKeys] = useState(false)
  const [showPrivate, setShowPrivate] = useState(false)
  const [configValid, setConfigValid] = useState(false)
  const [buildReady, setBuildReady] = useState(false)
  const [buildArtifacts, setBuildArtifacts] = useState<Artifact[]>([])
  const [buildRunning, setBuildRunning] = useState(false)
  const [buildFailed, setBuildFailed] = useState(false)
  const [completedSteps, setCompletedSteps] = useState<number[]>([])
  const [pendingStep, setPendingStep] = useState<{ from: number; to: number } | null>(null)
  const stepTransitionLock = useRef(false)
  const wizardNavRef = useRef<HTMLElement>(null)
  function selectKeyMode(mode: 'new' | 'existing') {
    if (mode === keyMode) return
    if (generated && keyMode === 'new' && !downloaded.includes('signing-keys.private.json') && !window.confirm('切换密钥来源将清除当前尚未备份的密钥，之后无法恢复。确定切换吗？')) return
    keyOperation.current++
    setKeyMode(mode); setGenerated(null); setGenerating(false); setGenerationError('')
    setDownloaded([]); setSavedKeys(false); setShowPrivate(false); setConfigValid(false)
    setCompletedSteps(items => items.filter(i => i === 0)); setBuildReady(false); setBuildFailed(false); setBuildArtifacts([])
  }
  async function generateFiles(file?: File) {
    if (!result || generating || generated) return
    if (keyMode === 'existing' && !file) return
    const operation = ++keyOperation.current
    setGenerating(true)
    setGenerationError('')
    try {
      if (!crypto.subtle) throw new Error('请通过 HTTPS 或本机地址打开，并使用新版浏览器。')
      let signing: { pair: CryptoKeyPair; exported: SigningKeys }
      if (keyMode === 'existing') {
        if (!file || file.size > 16384) throw new Error('请选择有效的原密钥备份文件')
        const keys = JSON.parse(await file.text())
        const decode = (value: string) => Uint8Array.from(atob(value.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0))
        if (typeof keys.publicKey !== 'string' || typeof keys.privateKey !== 'string' || decode(keys.publicKey).length !== 32 || decode(keys.privateKey).length !== 32) throw new Error('密钥备份格式不正确')
        const privateKey = await crypto.subtle.importKey('jwk', { kty: 'OKP', crv: 'Ed25519', x: keys.publicKey, d: keys.privateKey, ext: true }, 'Ed25519', false, ['sign'])
        const publicKey = await crypto.subtle.importKey('raw', decode(keys.publicKey), 'Ed25519', false, ['verify'])
        signing = { pair: { privateKey, publicKey }, exported: { publicKey: keys.publicKey, privateKey: keys.privateKey } }
        await signJson({ check: true }, signing.pair)
      } else signing = await createSigningKeys()
      const payload = { config_version: 1, app_name: result.app_name, logo_url: result.logo_url, avatar_url: result.avatar_url, panel_type: result.panel_type, api_base_list: result.api_base_list, api_prefix: result.api_prefix, invite_url_base: result.invite_url_base, update_enabled: result.update_enabled }
      const configFile = await signJson(payload, signing.pair)
      const backup = JSON.stringify({ format: 'litchi-unified-signing-key-v1', algorithm: 'Ed25519', encoding: 'base64url-unpadded', private_key_format: '32-byte-seed', purpose: ['config', 'update'], ...signing.exported }, null, 2)
      if (operation !== keyOperation.current) return
      setGenerated({ keys: signing.exported, configFile, backup })
    } catch (error) {
      if (operation !== keyOperation.current) return
      setGenerationError(keyMode === 'existing' ? '密钥导入或校验失败，请选择匹配的原密钥备份文件。' : error instanceof Error ? error.message : '生成失败，请重试。')
    } finally { if (operation === keyOperation.current) setGenerating(false) }
  }
  function saveFile(name: string, content: string) {
    downloadJson(name, content)
    setDownloaded(items => items.includes(name) ? items : [...items, name])
  }
  const stepTitles = ['填写配置', '保存密钥', '验证配置', '构建与下载', ...((step === 0 ? config : result || config).update_enabled ? ['生成更新配置'] : [])]
  const stepRef = useRef<HTMLDivElement>(null)
  const buildPanelRef = useRef<HTMLDivElement>(null)
  const previousBuildStep = useRef(step)
  useEffect(() => {
    const previous = previousBuildStep.current
    previousBuildStep.current = step
    if (previous === step) return
    ;(step === 3 ? buildPanelRef.current : stepRef.current)?.focus({ preventScroll: true })
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    const animation = (step === 3 ? buildPanelRef.current : stepRef.current)?.animate([
      { opacity: 0, transform: `translateX(${step > previous ? 8 : -8}px)` },
      { opacity: 1, transform: 'translateX(0)' },
    ], { duration: 220, easing: 'cubic-bezier(.16,1,.3,1)' })
    return () => animation?.cancel()
  }, [step])
  useEffect(() => {
    if (!pendingStep) return
    let cancelled = false
    const invalid = page !== 'build' || pendingStep.to === 1 && Object.keys(validateConfig(normalizeConfig(config))).length > 0 || pendingStep.to === 2 && (!generated || !savedKeys) || pendingStep.to === 3 && (!generated || !savedKeys || !configValid) || pendingStep.to === 4 && !buildReady
    if (invalid) {
      queueMicrotask(() => { if (!cancelled) { stepTransitionLock.current = false; setPendingStep(null) } })
      return () => { cancelled = true }
    }
    const media = matchMedia('(prefers-reduced-motion: reduce)')
    const animations: Animation[] = []
    const finish = () => {
      if (cancelled) return
      cancelled = true
      animations.forEach(animation => animation.cancel())
      stepTransitionLock.current = false
      setPendingStep(null)
      setStep(pendingStep.to)
      window.scrollTo({ top: 0, behavior: 'instant' })
    }
    const icon = wizardNavRef.current?.querySelector('[data-confirming="true"] svg')
    if (media.matches || !icon?.animate) {
      queueMicrotask(finish)
      return () => { cancelled = true }
    }
    animations.push(icon.animate([
      { opacity: .3, transform: 'scale(.8)' },
      { opacity: 1, transform: 'scale(1)' },
    ], { duration: 200, easing: 'cubic-bezier(.16,1,.3,1)' }))
    icon.querySelectorAll<SVGGeometryElement>('path, polyline').forEach(path => {
      const length = path.getTotalLength()
      animations.push(path.animate([
        { strokeDasharray: `${length}`, strokeDashoffset: length },
        { strokeDasharray: `${length}`, strokeDashoffset: 0 },
      ], { duration: 200, easing: 'ease-out' }))
    })
    const motionChanged = () => { if (media.matches) finish() }
    media.addEventListener('change', motionChanged)
    void Promise.all(animations.map(animation => animation.finished)).then(finish).catch(() => {
      // Cancellation on return, edits or unmount must not advance the wizard.
    })
    return () => {
      cancelled = true
      media.removeEventListener('change', motionChanged)
      animations.forEach(animation => animation.cancel())
    }
  }, [pendingStep, page, config, generated, savedKeys, configValid, buildReady])
  function go(next: number) {
    if (next !== step && buildRunning && !window.confirm('构建仍在后台继续。返回后如修改配置或密钥，将无法在本页继续跟踪当前任务；请优先留在此页等待完成。仍要离开当前步骤吗？')) return
    if (next > step) {
      if (stepTransitionLock.current) return
      if (next === 1 && Object.keys(validateConfig(normalizeConfig(config))).length || next === 2 && (!generated || !savedKeys) || next === 3 && (!generated || !savedKeys || !configValid) || next === 4 && !buildReady) return
      setCompletedSteps(items => items.includes(step) ? items : [...items, step])
      if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
        stepTransitionLock.current = true
        setPendingStep({ from: step, to: next })
        return
      }
    }
    stepTransitionLock.current = false
    setPendingStep(null)
    setStep(next); window.scrollTo({ top: 0, behavior: 'instant' })
  }
  useEffect(() => { document.documentElement.classList.toggle('dark', dark) }, [dark])
  function update<K extends keyof BuildConfig>(key: K, value: BuildConfig[K]) {
    if (generated && keyMode === 'new' && !downloaded.includes('signing-keys.private.json') && !window.confirm('修改配置将清除当前尚未备份的密钥，之后无法恢复。确定修改吗？')) return
    keyOperation.current++
    setGenerating(false)
    setGenerated(null)
    setCompletedSteps([])
    setBuildArtifacts([])
    setBuildFailed(false)
    setBuildReady(false)
    setConfigValid(false)
    setDownloaded([])
    setSavedKeys(false)
    setShowPrivate(false)
    setResult(null)
    setConfig(c => ({ ...c, [key]: value }))
    setErrors(e => { const next = { ...e }; delete next[key]; if (key === 'api_base_list') Object.keys(next).filter(k => k.startsWith('api-backup-')).forEach(k => delete next[k]); return next })
  }
  function textInput(key: 'app_name' | 'logo_url' | 'avatar_url' | 'api_prefix' | 'invite_url_base' | 'version') {
    return { id: key, value: config[key], 'aria-invalid': !!errors[key], 'aria-describedby': errors[key] ? `${key}-error` : undefined, onChange: (e: React.ChangeEvent<HTMLInputElement>) => update(key, e.target.value) }
  }
  function submit() {
    const clean = normalizeConfig(config)
    const next = validateConfig(clean)
    setErrors(next)
    const keys = Object.keys(next)
    if (keys.length) {
      if (next.invite_url_base || next.api_prefix || next.avatar_url) setAdvanced(true)
      const first = keys[0] === 'api_base_list' ? 'api-main' : keys[0]
      requestAnimationFrame(() => document.getElementById(first)?.focus())
      return
    }
    setResult(structuredClone(clean))
    go(1)
  }
  const selected = platforms.filter(p => config.platforms.includes(p.id))
  return <div className="simple-app">
    <header className="simple-header"><a href="#" className="simple-brand" onClick={e => { e.preventDefault(); window.scrollTo({ top: 0 }) }}><span><Layers3 size={20} /></span>Litchi Build</a><nav className="header-nav" aria-label="主导航">{[['build', '开始打包'], ['upgrade', '更新配置'], ['features', '功能介绍'], ['about', '关于项目']].map(([id, title]) => <button type="button" key={id} aria-current={page === id ? 'page' : undefined} onClick={() => { setPage(id); window.scrollTo({ top: 0 }) }}>{title}</button>)}</nav><Button variant="ghost" size="icon" onClick={() => setDark(!dark)} aria-label={dark ? '切换浅色主题' : '切换深色主题'}>{dark ? <Sun size={18} /> : <Moon size={18} />}</Button></header>
    <main className="simple-main"><section hidden={page !== 'build'}><div className="simple-title"><h1>打包你的客户端</h1><p>配置应用，保存密钥，检测文件，最后生成安装包。</p></div>
    <nav ref={wizardNavRef} className="wizard-nav" aria-label="打包步骤"><ol>{stepTitles.map((title, i) => { const completed = i === 0 && completedSteps.includes(0) && !!result || i === 1 && completedSteps.includes(1) && !!generated && savedKeys || i === 2 && completedSteps.includes(2) && configValid || i === 3 && buildReady; const reachable = i === 0 || i === 1 && !!result || i === 2 && !!generated && savedKeys || i === 3 && !!generated && savedKeys && configValid || i === 4 && buildReady || i === step; return <li key={title} className={i === 3 && buildFailed ? 'is-failed' : pendingStep?.from === i ? 'is-complete' : i === step ? 'is-current' : completed ? 'is-complete' : ''} data-confirming={pendingStep?.from === i || undefined} data-running={i === 3 && buildRunning || undefined}><button type="button" disabled={!reachable} onClick={() => go(i)} aria-current={i === step ? 'step' : undefined} aria-label={`${title}${completed ? '，已完成' : i === step ? '，当前步骤' : !reachable ? '，尚未完成前置步骤' : ''}`}><span>{i === 3 && buildFailed ? <CircleAlert size={15} /> : completed && (i !== step || pendingStep?.from === i) ? <Check size={15} /> : i + 1}</span><strong>{title}{i === 3 && buildFailed ? '（未完成）' : ''}</strong></button></li> })}</ol></nav>
    <div ref={stepRef} tabIndex={-1} role="region" aria-label={`打包：${stepTitles[step]}`} className="wizard-content" key={step}>
    {step === 0 && <Card className="simple-form-card"><CardContent><form onSubmit={e => { e.preventDefault(); submit() }} noValidate>
      <div className="config-primary-grid"><section aria-label="品牌配置">
      <div className="simple-section-heading"><h2>品牌配置</h2><span>名称与图标</span></div>
      <Field id="app_name" label="应用名称" error={errors.app_name}><Input {...textInput('app_name')} placeholder="输入客户端名称" maxLength={24} /></Field>
      <Field id="logo_url" label="应用图标" error={errors.logo_url}><IconPreview url={config.logo_url}><Input {...textInput('logo_url')} type="url" placeholder="粘贴图标的 HTTPS 直链" /></IconPreview></Field>
      </section><section aria-label="接口配置">
      <div className="simple-section-heading"><h2>接口配置</h2><span>连接你的面板</span></div>
      <Field id="panel_type" label="面板类型"><Select value={config.panel_type} onValueChange={v => { if (v) update('panel_type', v) }}><SelectTrigger id="panel_type" className="w-full"><SelectValue>{({ xiao_v2board: 'Xiao-V2Board', v2board: 'V2Board', xboard: 'Xboard' } as Record<string, string>)[config.panel_type]}</SelectValue></SelectTrigger><SelectContent><SelectItem value="xiao_v2board">Xiao-V2Board</SelectItem><SelectItem value="v2board">V2Board</SelectItem><SelectItem value="xboard">Xboard</SelectItem></SelectContent></Select></Field>
      <Field id="api-main" label="API 地址" error={errors.api_base_list} hint="每行一个 HTTPS 地址，第一行为主地址，其余为备用；可一次粘贴多行。"><textarea id="api-main" className="upgrade-textarea api-addresses-input" rows={3} spellCheck={false} autoCapitalize="none" value={config.api_base_list.join('\n')} aria-invalid={!!errors.api_base_list} aria-describedby={errors.api_base_list ? 'api-main-error' : 'api-main-hint'} onChange={e => update('api_base_list', e.target.value.split('\n'))} /><div className="api-probe-list">{config.api_base_list.map((url, i) => url.trim() && <div className="api-probe-line" key={`${i}|${url}|${config.api_prefix}|${config.panel_type}`}><span>{i === 0 ? '主地址' : `备用 ${i}`}</span><code>{url.trim()}</code><ApiProbe base={url} prefix={config.api_prefix} /></div>)}</div></Field>
      </section></div>
      <Separator className="simple-separator" />
      <details className="simple-more" open={advanced} onToggle={e => setAdvanced(e.currentTarget.open)}><summary><ChevronDown size={15} /><span>高级设置</span><small>路径、头像、邀请</small></summary><div className="simple-more-content">
      <Field id="api_prefix" label="API 路径前缀" error={errors.api_prefix} hint="留空表示无前缀。"><Input {...textInput('api_prefix')} placeholder="留空表示无路径前缀" /></Field>
      <Field id="avatar_url" label="默认头像地址" optional error={errors.avatar_url}><IconPreview url={config.avatar_url}><Input {...textInput('avatar_url')} type="url" placeholder="粘贴头像的 HTTPS 直链" /></IconPreview></Field>
      <Field id="invite_url_base" label="邀请页面基础地址" optional error={errors.invite_url_base} hint="接口未返回完整邀请地址时使用。"><Input {...textInput('invite_url_base')} type="url" placeholder="输入邀请页面的 HTTPS 基础地址" /></Field>
      </div></details>
      <Separator className="simple-separator" />
      <div className="simple-section-heading"><h2>打包设置</h2><span>选择需要的安装包</span></div>
      <Field id="platforms" label="目标平台" error={errors.platforms}><div className="simple-platforms" id="platforms" tabIndex={-1}>{platforms.map(({ id, name, ext, icon: Icon }) => <Label htmlFor={`platform-${id}`} key={id} className={`simple-platform ${config.platforms.includes(id) ? 'is-selected' : ''}`}><div><Icon size={21} /><Checkbox id={`platform-${id}`} checked={config.platforms.includes(id)} onCheckedChange={checked => update('platforms', checked ? [...config.platforms, id] : config.platforms.filter(p => p !== id))} /></div><strong>{name}</strong><small>{ext} 安装包</small></Label>)}</div></Field>
      <div className="simple-switch"><div><Label htmlFor="update_enabled">自动检查更新</Label><p>开启：允许客户端检查新版本；发布新版时还需生成并上传更新配置，流程会增加“生成更新配置”步骤。</p><p>关闭：不检查客户端新版本，程序升级需手动下载安装包；不影响通过 config.json 更新支持的远程配置。</p></div><Switch id="update_enabled" checked={config.update_enabled} onCheckedChange={v => update('update_enabled', v)} /></div>
      <div className="simple-submit"><p>{selected.length ? `已选择 ${selected.map(p => p.name).join('、')}` : '请选择需要打包的平台'}</p><Button type="submit">下一步：保存密钥<ArrowRight size={16} /></Button></div>
    </form></CardContent></Card>}
    {step === 1 && <Card className="simple-form-card"><CardContent>
      <div className="wizard-heading"><span className="wizard-icon"><KeyRound size={22} /></span><h2>{keyMode === 'existing' ? '导入原密钥，生成配置' : '先保存密钥，再上传文件'}</h2><p>密钥用于确认配置和更新来自你，防止文件被冒充或篡改。</p></div>
      <div className="wizard-warning"><LockKeyhole size={18} /><div><strong>私钥只留在你手里，不要公开上传。</strong><p>私钥丢失后，将无法热更新现有客户端的配置或签署新的更新文件。密钥同时决定品牌的固定应用身份：同一品牌升级请导入原密钥；不同品牌请分别生成密钥。更换密钥会生成独立新应用，不覆盖旧应用，也不迁移旧数据。请务必离线备份。</p></div></div>
      <div className="key-workflow-grid"><section className="key-workflow-group" aria-label="生成或导入密钥"><h3 className="key-workflow-title"><span>1</span>生成或导入密钥</h3>
      <div className="site-nav key-mode-nav" role="group" aria-label="密钥来源" style={{ '--nav-index': keyMode === 'new' ? 0 : 1 } as React.CSSProperties}><span className="site-nav-pill" aria-hidden="true" />{([['new', '自动生成密钥'], ['existing', '已有密钥']] as const).map(([id, title]) => <button type="button" key={id} aria-pressed={keyMode === id} onClick={() => selectKeyMode(id)}>{title}</button>)}</div>
      {keyMode === 'existing' && !generated && <Field id="build-existing-key" label="原密钥备份"><Input id="build-existing-key" type="file" accept=".json,application/json" disabled={generating} onChange={e => { const file = e.target.files?.[0]; e.target.value = ''; if (file) void generateFiles(file) }} /></Field>}
      <div className="wizard-key-groups"><section className="wizard-key-group"><h3>签名密钥<span>{generated ? '已就绪' : generating ? '校验中' : keyMode === 'existing' ? '待导入' : '待生成'}</span></h3><p>同一组密钥签署配置与更新，公钥写入客户端验证。</p><div className="wizard-key-row"><span>公钥</span><code>{generated?.keys.publicKey || (generating ? keyMode === 'new' ? '正在生成…' : '正在校验…' : keyMode === 'existing' ? '导入并校验后显示' : '尚未生成')}</code></div><div className="wizard-key-row"><span>私钥</span><code>{generated ? showPrivate ? generated.keys.privateKey : '••••••••••••••••••••••••' : keyMode === 'existing' ? '导入后隐藏，仅手动显示' : '尚未生成，生成后默认隐藏'}</code></div></section></div>
      {generated ? <Button variant="outline" className="wizard-full-button" onClick={() => setShowPrivate(!showPrivate)}>{showPrivate ? '隐藏私钥' : '显示私钥'}</Button> : keyMode === 'new' ? <Button className="wizard-full-button" disabled={generating} onClick={() => void generateFiles()}><KeyRound size={16} />{generating ? '正在生成与校验…' : '生成密钥并签署配置'}</Button> : generating ? <p className="simple-hint" role="status">正在校验原密钥并签署配置…</p> : null}
      {generationError && <p className="simple-error" role="alert">{generationError}</p>}
      <p className="simple-hint">{keyMode === 'existing' ? '沿用原密钥，原备份无需重复下载。密钥仅在本页内存中使用。' : '密钥仅保留在当前页面内存中，刷新或关闭即丢失。先下载备份。'}</p>
      </section><section className="key-workflow-group" aria-label="下载并确认保存"><h3 className="key-workflow-title"><span>2</span>下载并确认保存</h3>
      {keyMode === 'new' && <div className="wizard-file"><LockKeyhole size={20} /><div><strong>密钥备份文件</strong><p>包含一组公私钥，仅供自己保存。</p></div><Button variant="outline" size="sm" disabled={!generated} onClick={() => generated && saveFile('signing-keys.private.json', generated.backup)}>{downloaded.includes('signing-keys.private.json') ? '再次下载' : generated ? '保存备份' : '生成后可保存'}</Button></div>}
      <div className="wizard-file"><FileJson size={20} /><div><strong>config.json</strong><p>签名应用配置，下载后公开上传。</p></div><Button variant="outline" size="sm" disabled={!generated} onClick={() => generated && saveFile('config.json', generated.configFile)}>{generated ? '下载文件' : keyMode === 'existing' ? '导入后可下载' : '生成后可下载'}</Button></div>
      <Label className="wizard-saved"><Checkbox disabled={!generated || !(keyMode === 'existing' ? ['config.json'] : ['signing-keys.private.json', 'config.json']).every(name => downloaded.includes(name))} checked={savedKeys} onCheckedChange={checked => setSavedKeys(checked === true)} />{keyMode === 'existing' ? '我已保存新的配置文件' : '我已保存私钥备份和配置文件'}</Label>
      </section></div>
      <div className="wizard-actions"><Button variant="ghost" onClick={() => go(0)}><ArrowLeft size={15} />返回修改</Button><Button variant={generated && savedKeys ? 'default' : 'outline'} disabled={!generated || !savedKeys} onClick={() => go(2)}>下一步：验证配置<ArrowRight size={15} /></Button></div>
    </CardContent></Card>}
    {step === 2 && <Card className="simple-form-card"><CardContent>
      <div className="wizard-heading"><span className="wizard-icon"><ShieldCheck size={22} /></span><h2>上传文件，填写访问地址</h2><p>将 config.json 上传到支持 HTTPS 公开访问的位置。</p></div>
      <Field id="config-url" label="配置文件地址"><div className="api-address-item file-input-control"><Input id="config-url" type="url" value={configUrl} placeholder="https://example.com/config.json" onChange={e => { setConfigUrl(e.target.value); setConfigValid(false) }} />{generated && <SignedFileProbe key={`${configUrl}|${generated.keys.publicKey}`} url={configUrl} expected={generated.configFile} publicKey={generated.keys.publicKey} onResult={setConfigValid} />}</div></Field>
      <aside className="config-address-notice" aria-label="配置地址重要说明"><strong>重要：此地址会写入安装包，已分发客户端无法直接更换。</strong><p>请使用长期稳定、可持续维护的 HTTPS 地址，不要使用临时链接。后续可在此地址更新配置文件内容，但更换客户端内置地址需要重新打包并让用户安装新版。</p></aside>
      <div className="wizard-actions"><Button variant="ghost" onClick={() => go(1)}><ArrowLeft size={15} />返回上一步</Button><Button disabled={!configValid} onClick={() => go(3)}>下一步：构建与下载<ArrowRight size={15} /></Button></div>
    </CardContent></Card>}
    {step === 4 && generated && result?.update_enabled && <><UpdateSetup keys={generated.keys} targets={result.platforms} configUrl={configUrl} artifacts={buildArtifacts} /><div className="wizard-actions"><Button variant="ghost" onClick={() => go(3)}><ArrowLeft size={15} />返回构建</Button></div></>}
    </div>
    {generated && result && <div ref={buildPanelRef} tabIndex={-1} role="region" aria-label="构建与下载" hidden={step !== 3}><Card className="simple-form-card"><CardContent><BuildJob key={`${configUrl}|${generated.keys.publicKey}|${generated.configFile}|${result.platforms.join(',')}`} configUrl={configUrl} publicKey={generated.keys.publicKey} configFile={generated.configFile} targets={result.platforms} verified={configValid} onComplete={setBuildReady} onRunning={setBuildRunning} onFailed={setBuildFailed} onArtifacts={setBuildArtifacts} /><div className="wizard-actions"><Button variant="ghost" onClick={() => go(2)}><ArrowLeft size={15} />返回验证配置</Button>{buildRunning && <p className="simple-hint build-action-hint">构建自动进行中，无需重复提交；请勿刷新或关闭页面。</p>}{result.update_enabled && buildReady && <Button onClick={() => go(4)}>下一步：生成更新配置</Button>}</div></CardContent></Card></div>}
    </section>
    <section hidden={page !== 'upgrade'}><UpgradePage active={page === 'upgrade'} /></section>
    <section hidden={page !== 'features'}><div className="simple-title"><h1>功能介绍</h1><p>你的品牌，你的配置，你的客户端。</p></div><Card className="simple-form-card"><CardContent className="info-content"><h2>填写位置与用途</h2><ul className="feature-steps"><li>第 1 步 · 品牌配置：应用名称用于客户端标题和安装包名称；应用图标填写 HTTPS 图片直链。接口配置选择面板类型，API 地址每行一个，第一行为主地址。高级设置填写 API 路径前缀、默认头像和邀请页面基础地址。</li><li>第 1 步 · 打包设置：选择 Windows、Android 或 macOS；自动检查更新只控制程序版本检查，不关闭配置热更新。</li><li>第 2 步 · 保存密钥：新品牌生成密钥，同品牌升级导入原备份。私钥备份仅离线保存；config.json 需要公开托管。</li><li>第 3 步 · 验证配置：填写 config.json 的长期 HTTPS 直链，验证内容和签名后才能构建。</li><li>第 4 步 · 构建与下载：查看平台进度，及时下载并转存安装包；本站仅临时保留 3 天。</li><li>第 5 步 · 生成更新配置：长期下载链接填写自己托管的安装包直链，SHA-256 可填入本次构建校验值，不会自动填入本站临时链接。将 update.json 上传至页面指定地址后检测。</li></ul><h2>品牌与面板</h2><p>自定义应用名称、图标和头像，支持 Xiao-V2Board、V2Board 与 Xboard，可配置多个 API 地址。</p><h2>多平台打包</h2><p>目标平台包含 Windows、Android、macOS。验证公开配置后可提交云端构建，并查看各平台进度及下载可用安装包。</p><h2>配置热更新</h2><p>使用原密钥签署新的 config.json，替换原地址文件。无需重新安装即可更新支持的远程配置，不能替换客户端程序代码。</p><h2>客户端升级</h2><p>新版安装包发布后，生成并签署 update.json。客户端开启更新检查后，从配置同目录读取并验证更新信息。</p><h2>配置文件与长期地址</h2><p>将生成的 config.json 上传至支持 HTTPS 公开访问的位置，供构建验证与客户端读取。地址会编译写入安装包，已分发客户端无法直接更换；请使用长期稳定、可持续维护的域名或存储路径，不要使用临时链接。</p><p>地址不变，配置内容可更新：使用原密钥签署新的 config.json，覆盖原地址文件，客户端即可在后续成功读取时应用支持的远程配置。若原地址长期失效，应优先恢复原域名或路径；确实无法恢复时，需要使用新地址重新打包并让用户安装新版。</p><h2>配置热更新与程序升级</h2><p>应用名称、图标、API 地址等支持的远程配置通过 config.json 更新，不依赖“自动检查更新”开关，不能替换客户端程序代码。</p><p>开启自动检查更新：允许客户端检查软件新版本；实际检查还受客户端设置和检查条件约束。发布新版安装包时，还需生成并上传更新配置，打包向导因此增加“生成更新配置”步骤。</p><p>关闭自动检查更新：不检查客户端新版本，程序升级需手动下载安装包，但仍可通过 config.json 更新支持的远程配置。下载安装的具体操作取决于平台及系统权限，不承诺静默或一键安装。</p><h2>更新配置使用步骤</h2><ol className="feature-steps"><li>导入与读取：导入原密钥备份，填写现有线上 config.json 地址并读取配置。私钥仅在当前页面内存中使用，刷新或关闭即清除。</li><li>修改配置：调整应用名称、图标、API 地址（一行一个）及高级设置中的扩展字段。</li><li>下载与检测：下载新的 config.json，覆盖原地址文件；等待缓存更新后点击检测。签名必须沿用原密钥，请妥善保存备份。</li></ol><h2>配置文件托管</h2><p>推荐使用自己的 Cloudflare R2 绑定长期自定义域名，或自有服务器的 HTTPS 静态站点目录，托管 config.json、update.json 和安装包。无论选择哪种方式，都需保证 HTTPS 公网直链长期有效、无需登录且不受防盗链拦截；更新时覆盖原路径文件，并留意缓存。</p><h2>本地签名</h2><p>私钥仅在当前页面内存中使用，不上传服务器。配置与更新文件共用一组 Ed25519 密钥。</p></CardContent></Card></section>
    <section hidden={page !== 'about'}><div className="simple-title"><h1>关于项目</h1><p>Litchi Build · 客户端自助打包工具</p></div><Card className="simple-form-card"><CardContent className="info-content"><h2>让配置与交付更直接</h2><p>为 Litchi 客户端配置品牌与面板，生成签名文件，并管理后续配置与版本更新。</p><h2>更新由你决定</h2><p>配置地址、签名密钥和版本发布由使用者控制。项目源码的修复需要重新构建对应客户端，才会进入安装包。</p><h2>当前进度</h2><p>已提供本地签名、文件检测、云端构建及安装包下载。各平台是否成功以任务实际状态为准；Windows 未作代码签名，macOS 为临时签名且未经公证。</p></CardContent></Card></section>
    <footer className="simple-footer">Litchi Build<span>配置你的品牌，交付你的客户端。</span></footer></main>
  </div>
}
