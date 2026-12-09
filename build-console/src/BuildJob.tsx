import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Check, CircleAlert, Clock3, LoaderCircle } from 'lucide-react'
import type { Platform } from './build-config'

export type Artifact = { id: string; name: string; size: number; platform: Platform; url: string; sha256: string; version?: string | null; expiresAt?: string | null }
type PlatformState = { platform: Platform; phase: string; status: string; conclusion: string | null }
type Job = { attempt?: number; status: string; conclusion: string | null; artifacts: Artifact[]; platforms?: PlatformState[] }
export function BuildJob({ configUrl, publicKey, configFile, targets, verified, onComplete, onRunning, onFailed, onArtifacts }: { configUrl: string; publicKey: string; configFile: string; targets: Platform[]; verified: boolean; onComplete: (ready: boolean) => void; onRunning?: (running: boolean) => void; onFailed?: (failed: boolean) => void; onArtifacts?: (artifacts: Artifact[]) => void }) {
  const [requestId, setRequestId] = useState('')
  const [job, setJob] = useState<Job | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [refresh, setRefresh] = useState(0)
  const [startedAt, setStartedAt] = useState(0)
  const [now, setNow] = useState(0)
  const [downloadNotice, setDownloadNotice] = useState('')
  const allReady = !!job && targets.every(p => job.artifacts.some(a => a.platform === p))
  const running = busy || (!!requestId && (job?.status !== 'completed' || !!job?.platforms?.some(p => p.phase === 'verifying')))
  const failed = !running && ((!!job && !allReady && job.status === 'completed') || (!requestId && !!error))
  useEffect(() => { onRunning?.(running) }, [running, onRunning])
  useEffect(() => { onArtifacts?.(job?.artifacts || []) }, [job, onArtifacts])
  useEffect(() => { onFailed?.(failed) }, [failed, onFailed])
  useEffect(() => {
    if (!running) return
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [running])
  const submitId = useRef('')
  const submitting = useRef(false)
  const retryAttempt = useRef(0)
  const retrySelection = useRef<Platform[]>([])
  const callback = useRef(onComplete)
  useEffect(() => { callback.current = onComplete }, [onComplete])
  useEffect(() => { callback.current(false) }, [])
  useEffect(() => {
    const expiries = (job?.artifacts || []).map(a => Date.parse(a.expiresAt || '')).filter(t => Number.isFinite(t) && t > Date.now())
    if (!expiries.length) return
    const timer = setTimeout(() => {
      const expired = (job?.artifacts || []).filter(a => a.expiresAt && Date.now() >= Date.parse(a.expiresAt))
      setJob(current => current ? { ...current, artifacts: current.artifacts.filter(a => !expired.some(e => e.id === a.id)), platforms: current.platforms?.map(p => expired.some(a => a.platform === p.platform) ? { ...p, phase: 'expired' } : p) } : current)
      callback.current(false)
      setRefresh(n => n + 1)
    }, Math.min(Math.max(0, Math.min(...expiries) - Date.now()) + 100, 2147483647))
    return () => clearTimeout(timer)
  }, [job])
  const headers = () => ({ 'Content-Type': 'application/json' })
  async function parse(response: Response) {
    if (!response.headers.get('Content-Type')?.includes('application/json')) throw new Error('构建接口不可用，请确认服务已部署。')
    const body = await response.json()
    if (!response.ok) throw new Error(body.message || '构建请求失败')
    return body
  }
  async function start() {
    if (submitting.current || busy || !verified) return
    submitting.current = true
    setBusy(true); setError(''); setStartedAt(Date.now()); setNow(Date.now())
    submitId.current ||= crypto.randomUUID()
    try {
      const body = await parse(await fetch('/api/builds', { method: 'POST', headers: headers(), signal: AbortSignal.timeout(20000), body: JSON.stringify({ requestId: submitId.current, configUrl, publicKey, expectedPayload: JSON.parse(configFile).payload_b64, platforms: targets }) }))
      setRequestId(body.requestId); setJob({ status: 'pending', conclusion: null, artifacts: [] })
    } catch (e) { setError(e instanceof Error ? e.message : '构建提交失败') } finally { submitting.current = false; setBusy(false) }
  }
  async function retryBuild(platform?: Platform) {
    if (submitting.current || running || !verified || !job?.attempt) return
    const selected = platform ? [platform] : targets.filter(p => !job.artifacts.some(a => a.platform === p) && job.platforms?.find(s => s.platform === p)?.phase !== 'expired')
    if (!selected.length || !window.confirm(`仅重新构建 ${selected.map(p => names[p]).join('、')}，保留其他有效安装包。沿用原任务源码、配置和构建编号，并消耗构建额度。是否继续？`)) return
    submitting.current = true
    setBusy(true); setError('')
    try {
      const body = await parse(await fetch(`/api/builds/${requestId}/retry`, {method:'POST', headers:headers(), signal:AbortSignal.timeout(20000), body:JSON.stringify({attempt:job.attempt, ...(platform ? {platform} : {})})}))
      retryAttempt.current = body.attempt
      retrySelection.current = selected
      setJob(current => current ? {...current,status:'pending',artifacts:current.artifacts.filter(a => !selected.includes(a.platform)),platforms:current.platforms?.map(p => selected.includes(p.platform) ? {...p,phase:'queued',status:'queued',conclusion:null} : p)} : current)
      callback.current(false)
      setStartedAt(Date.now()); setNow(Date.now()); setRefresh(n => n + 1)
    } catch (e) { setError(e instanceof Error ? e.message : '重试提交失败；可再次点击，服务端会检查原任务轮次，避免重复重跑。') }
    finally { submitting.current = false; setBusy(false) }
  }
  useEffect(() => {
    if (!requestId) return
    const controller = new AbortController()
    let timer: ReturnType<typeof setTimeout>
    async function poll() {
      try {
        const response = await fetch(`/api/builds/${requestId}`, { signal: AbortSignal.any([controller.signal, AbortSignal.timeout(20000)]) })
        const next: Job = await parse(response)
        if (controller.signal.aborted) return
        if (retryAttempt.current && (!next.attempt || next.attempt < retryAttempt.current || (next.status === 'completed' && retrySelection.current.some(p => next.platforms?.find(s => s.platform === p)?.status !== 'completed')))) {
          timer = setTimeout(poll, 10000)
          return
        }
        retryAttempt.current = 0
        retrySelection.current = []
        setJob(next); setError('')
        callback.current(targets.every(p => next.artifacts.some(a => a.platform === p)))
        if (next.status !== 'completed' || next.platforms?.some(p => p.phase === 'verifying')) timer = setTimeout(poll, 10000)
      } catch {
        if (!controller.signal.aborted) {
          setError('暂时无法获取进度，正在自动重试。')
          timer = setTimeout(poll, 10000)
        }
      }
    }
    void poll()
    return () => { controller.abort(); clearTimeout(timer) }
  }, [requestId, refresh, targets])
  function download(file: Artifact) {
    if (file.expiresAt && Date.now() >= Date.parse(file.expiresAt)) { setError('安装包已超过 3 天保留期，请重新构建。'); setRefresh(n => n + 1); return }
    const url = new URL(file.url)
    if (url.protocol !== 'https:' || !/^[a-z0-9-]+\.r2\.dev$/.test(url.hostname)) {
      setError('安装包下载地址无效。'); return
    }
    const link = document.createElement('a')
    link.href = url.href; link.rel = 'noopener'; link.target = '_blank'
    link.click()
    setDownloadNotice('下载已交给浏览器，请在下载列表查看进度。')
  }
  const readyCount = targets.filter(p => job?.artifacts.some(a => a.platform === p)).length
  const names: Record<string, string> = { windows: 'Windows', android: 'Android', macos: 'macOS' }
  const phaseLabels: Record<string, string> = {expired:'安装包已过期，请重新构建',queued:'正在等待构建环境',building:'正在构建安装包',uploading:'正在上传安装包',upload_failed:'安装包上传失败',ready:'安装包已就绪',verifying:'正在确认下载文件',failed:'构建未完成'}
  const phaseOf = (p: Platform) => job?.artifacts.some(a => a.platform === p) ? 'ready' : job?.platforms?.find(s => s.platform === p)?.phase || (job?.status === 'completed' ? 'failed' : 'queued')
  const status = busy ? '正在提交构建任务' : !job ? '等待提交' : targets.length === 1 ? `${names[targets[0]]} ${phaseLabels[phaseOf(targets[0])] || '正在处理构建任务'}` : allReady ? '安装包已就绪' : readyCount > 0 ? `${readyCount} / ${targets.length} 个平台已就绪` : running ? '正在生成安装包' : '构建未完成'
  const waiting = !busy && targets.every(p => phaseOf(p) === 'queued')
  const seconds = Math.max(0, Math.floor((now - startedAt) / 1000))
  return <div>
    {!requestId && !busy && <div className="wizard-build-lock"><div><strong>{verified ? '配置已验证，可以提交构建' : '请先返回完成文件检测'}</strong><p>只提交公开配置和公钥，私钥不上传。构建会消耗管理员的构建额度。</p></div></div>}
    {!requestId && <Button className="wizard-full-button" disabled={!verified || busy} onClick={() => void start()}>{busy ? '正在提交…' : '开始构建'}</Button>}
    {(requestId || busy) && <div className="build-status"><div role="status" aria-live="polite" aria-atomic="true" className={`build-status-heading${failed ? ' is-failed' : ''}`}>{running ? <LoaderCircle aria-hidden="true" size={24} className={`api-status-spinner${waiting ? ' is-waiting' : ''}`} /> : allReady ? <Check aria-hidden="true" size={24} className="build-success-icon" /> : <CircleAlert aria-hidden="true" size={24} />}<strong className="build-status-label" key={status}>{status}</strong></div><div className="build-status-meta"><span>{running ? `已用时 ${Math.floor(seconds / 60)} 分 ${seconds % 60} 秒 · 状态自动更新` : '状态已更新'}</span>{requestId && <button type="button" className="build-refresh" onClick={() => setRefresh(n => n + 1)}>刷新状态</button>}</div></div>}
    {error && <p role="alert" className="simple-error">{error}</p>}
    {failed && job && <p className="simple-error">{job?.platforms?.some(p => p.phase === 'expired') ? '临时安装包已过期，本站不提供长期托管。请重新构建获取安装包。' : job.conclusion === 'cancelled' ? '构建任务已取消。' : job.conclusion === 'timed_out' ? '构建任务超时。' : targets.some(p => phaseOf(p) === 'upload_failed') ? '安装包未能上传，暂时无法提供对应平台的下载。' : '尚未获得全部目标平台的有效安装包，构建服务未返回更具体的失败原因。'}</p>}
    {failed && job?.attempt && <div className="config-address-notice"><strong>只补构建失败平台，成功包保留。</strong><p>重试沿用原任务源码、配置、公钥和构建编号，并消耗构建额度。已过期的平台需单独重新构建。</p>{targets.filter(p => phaseOf(p) !== 'ready' && phaseOf(p) !== 'expired').length > 1 && <Button disabled={!verified || busy} onClick={() => void retryBuild()}>重试全部失败平台</Button>}{targets.filter(p => phaseOf(p) !== 'ready').map(p => <Button key={p} variant="outline" disabled={!verified || busy} onClick={() => void retryBuild(p)}>{phaseOf(p) === 'expired' ? '重新构建' : '重试'} {names[p]}</Button>)}</div>}
    {job && targets.length > 1 && targets.map(platform => {
      const phase = phaseOf(platform)
      return <p role="status" aria-atomic="true" className="simple-hint build-platform" data-phase={phase} key={platform}><span key={phase}>{phase === 'ready' ? <Check size={15} /> : ['failed', 'upload_failed', 'expired'].includes(phase) ? <CircleAlert size={15} /> : <Clock3 size={15} />}</span>{names[platform]} · <span className="build-status-label" key={`${platform}-${phase}`}>{phaseLabels[phase]}</span></p>
    })}
    {!!job?.artifacts.length && <aside className="config-address-notice" aria-label="安装包转存提醒"><strong>本站仅作短期中转，安装包临时保留 3 天。</strong><p>请及时下载，并转存到自己的 Cloudflare R2 或自有服务器长期存储。临时下载链接不可用于客户端长期更新；构建完成不等于已发布更新。</p></aside>}
    {job?.artifacts.map(file => <div className="simple-result-file build-artifact" key={file.id}><div><strong>{names[file.platform]} 安装包</strong><p>{file.name} · {(file.size / 1048576).toFixed(1)} MB</p>{file.expiresAt && <p>临时保留 3 天 · 到期时间：{new Date(file.expiresAt).toLocaleString('zh-CN')}。请下载并上传到自己的长期存储。</p>}<details><summary>SHA-256 校验值</summary><code style={{ overflowWrap: 'anywhere' }}>{file.sha256}</code></details></div><Button variant="outline" onClick={() => download(file)}>下载安装包</Button></div>)}
    {downloadNotice && <p role="status" className="simple-hint">{downloadNotice}</p>}
    {!!job?.artifacts.length && <details className="build-download-notes"><summary>下载须知</summary><p>请在浏览器下载列表查看进度。下载完成不等于发布客户端更新。</p>{job.artifacts.some(a => a.platform === 'windows') && <p>Windows 安装包未作代码签名，系统可能提示未知发布者。</p>}{job.artifacts.some(a => a.platform === 'macos') && <p>macOS 安装包为临时签名、未经公证，系统可能提示安全限制。</p>}</details>}
  </div>
}
