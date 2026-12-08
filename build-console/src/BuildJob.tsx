import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Check, CircleAlert, Clock3, LoaderCircle, PackageCheck } from 'lucide-react'
import type { Platform } from './build-config'

type Artifact = { id: string; name: string; size: number; platform: Platform; url: string; sha256: string }
type PlatformState = { platform: Platform; phase: string; status: string; conclusion: string | null }
type Job = { status: string; conclusion: string | null; artifacts: Artifact[]; platforms?: PlatformState[] }
export function BuildJob({ configUrl, publicKey, configFile, targets, verified, onComplete }: { configUrl: string; publicKey: string; configFile: string; targets: Platform[]; verified: boolean; onComplete: (ready: boolean) => void }) {
  const [requestId, setRequestId] = useState('')
  const [job, setJob] = useState<Job | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [refresh, setRefresh] = useState(0)
  const [startedAt, setStartedAt] = useState(0)
  const [now, setNow] = useState(0)
  const [checkedAt, setCheckedAt] = useState(0)
  const [downloadNotice, setDownloadNotice] = useState('')
  const running = busy || (!!requestId && job?.status !== 'completed')
  useEffect(() => {
    if (!running) return
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [running])
  const submitId = useRef('')
  const callback = useRef(onComplete)
  useEffect(() => { callback.current = onComplete }, [onComplete])
  const headers = () => ({ 'Content-Type': 'application/json' })
  async function parse(response: Response) {
    if (!response.headers.get('Content-Type')?.includes('application/json')) throw new Error('构建接口不可用，请确认服务已部署。')
    const body = await response.json()
    if (!response.ok) throw new Error(body.message || '构建请求失败')
    return body
  }
  async function start() {
    if (busy || !verified) return
    setBusy(true); setError(''); setStartedAt(Date.now()); setNow(Date.now())
    submitId.current ||= crypto.randomUUID()
    try {
      const body = await parse(await fetch('/api/builds', { method: 'POST', headers: headers(), signal: AbortSignal.timeout(20000), body: JSON.stringify({ requestId: submitId.current, configUrl, publicKey, expectedPayload: JSON.parse(configFile).payload_b64, platforms: targets }) }))
      setRequestId(body.requestId); setJob({ status: 'pending', conclusion: null, artifacts: [] })
    } catch (e) { setError(e instanceof Error ? e.message : '构建提交失败') } finally { setBusy(false) }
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
        setJob(next); setError(''); setCheckedAt(Date.now())
        callback.current(targets.every(p => next.artifacts.some(a => a.platform === p)))
        if (next.status !== 'completed' || next.platforms?.some(p => p.phase === 'verifying')) timer = setTimeout(poll, 10000)
      } catch (e) {
        if (!controller.signal.aborted) {
          setError(`${e instanceof Error ? e.message : '状态读取失败'}；10 秒后自动重试，也可手动查询。`)
          timer = setTimeout(poll, 10000)
        }
      }
    }
    void poll()
    return () => { controller.abort(); clearTimeout(timer) }
  }, [requestId, refresh, targets])
  function download(file: Artifact) {
    const url = new URL(file.url)
    if (url.protocol !== 'https:' || !/^[a-z0-9-]+\.r2\.dev$/.test(url.hostname)) {
      setError('安装包下载地址无效。'); return
    }
    const link = document.createElement('a')
    link.href = url.href; link.rel = 'noopener'; link.target = '_blank'
    link.click()
    setDownloadNotice('已交给浏览器从 R2 直接下载，请在浏览器下载列表查看进度。')
  }
  const readyCount = targets.filter(p => job?.artifacts.some(a => a.platform === p)).length
  const status = busy ? '正在提交构建请求…' : !job ? '等待提交' : job.status === 'completed' ? readyCount === targets.length ? '构建完成，安装包已上传 R2' : readyCount > 0 ? `部分成功：${readyCount} / ${targets.length} 个平台可下载` : '暂无可下载安装包，请查看各平台状态' : '正在云端构建与上传'
  const phaseLabels: Record<string, string> = {queued:'等待构建环境',building:'正在打包',uploading:'正在上传 R2',upload_failed:'上传 R2 失败',ready:'已上传，可下载',verifying:'正在确认 R2 下载文件',failed:'构建未成功（环境分配、取消或编译错误）'}
  const seconds = Math.max(0, Math.floor((now - startedAt) / 1000))
  return <div>
    {!requestId && !busy && <div className="wizard-build-lock"><div><strong>{verified ? '配置已验证，可以提交构建' : '请先返回完成文件检测'}</strong><p>只提交公开配置和公钥，私钥不上传。构建会消耗管理员的构建额度。</p></div></div>}
    {!requestId && <Button className="wizard-full-button" disabled={!verified || busy} onClick={() => void start()}>{busy ? '正在提交…' : '开始构建'}</Button>}
    <div role="status" aria-live="polite" className="simple-hint build-status"><div className="build-status-heading">{running ? <LoaderCircle size={19} className="api-status-spinner" /> : readyCount > 0 ? <PackageCheck size={19} className="build-success-icon" /> : requestId ? <CircleAlert size={19} /> : <Clock3 size={19} />}<strong className="build-status-label" key={status}>{status}</strong></div>{running && <><div className="build-activity" role="progressbar" aria-label="构建进行中" /><p>已等待 {Math.floor(seconds / 60)} 分 {seconds % 60} 秒 · 自动查询中</p><p>云端构建暂不提供精确百分比，请勿关闭或刷新页面。</p></>}{checkedAt > 0 && <p>最近查询：{new Date(checkedAt).toLocaleTimeString('zh-CN')}</p>}</div>
    {error && <p role="alert" className="simple-error">{error}</p>}
    {requestId && <Button variant="outline" onClick={() => setRefresh(n => n + 1)}>重新查询状态</Button>}
    {job && targets.map(platform => {
      const phase = job.platforms?.find(p => p.platform === platform)?.phase || 'queued'
      return <p className="simple-hint build-platform" data-phase={phase} key={platform}><span key={phase}>{phase === 'ready' ? <Check size={15} /> : ['failed', 'upload_failed'].includes(phase) ? <CircleAlert size={15} /> : phase === 'queued' ? <Clock3 size={15} /> : <LoaderCircle size={15} className="api-status-spinner" />}</span>{platform} · <span className="build-status-label" key={`${platform}-${phase}`}>{phaseLabels[phase]}</span></p>
    })}
    {job?.artifacts.map(file => <div className="simple-result-file build-artifact" key={file.id}><div><strong>{file.platform} 安装包</strong><p>{file.name} · {(file.size / 1048576).toFixed(1)} MB · R2 直链</p><details><summary>SHA-256 校验值</summary><code style={{ overflowWrap: 'anywhere' }}>{file.sha256}</code></details></div><Button variant="outline" onClick={() => download(file)}>下载安装包</Button></div>)}
    {downloadNotice && <p role="status" className="simple-hint">{downloadNotice}</p>}
    <p className="simple-hint">R2 安装包由浏览器直接下载，保留时间由存储策略决定。macOS 为临时签名、未经公证；Windows 安装包未作代码签名。此处下载不等于发布客户端更新。</p>
  </div>
}
