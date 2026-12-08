import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import type { Platform } from './build-config'

type Artifact = { id: number; name: string; size: number; platform: Platform }
type Job = { status: string; conclusion: string | null; artifacts: Artifact[] }
export function BuildJob({ configUrl, publicKey, configFile, targets, verified, onComplete }: { configUrl: string; publicKey: string; configFile: string; targets: Platform[]; verified: boolean; onComplete: (ready: boolean) => void }) {
  const [token, setToken] = useState('')
  const [requestId, setRequestId] = useState('')
  const [job, setJob] = useState<Job | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [downloading, setDownloading] = useState<number | null>(null)
  const [refresh, setRefresh] = useState(0)
  const submitId = useRef('')
  const callback = useRef(onComplete)
  useEffect(() => { callback.current = onComplete }, [onComplete])
  const headers = () => ({ Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' })
  async function parse(response: Response) {
    if (!response.headers.get('Content-Type')?.includes('application/json')) throw new Error('构建接口不可用，请确认服务已部署。')
    const body = await response.json()
    if (!response.ok) throw new Error(body.message || '构建请求失败')
    return body
  }
  async function start() {
    if (busy || !verified || !token.trim()) return
    setBusy(true); setError('')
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
        const response = await fetch(`/api/builds/${requestId}`, { headers: { Authorization: `Bearer ${token}` }, signal: AbortSignal.any([controller.signal, AbortSignal.timeout(20000)]) })
        const next: Job = await parse(response)
        if (controller.signal.aborted) return
        setJob(next); setError('')
        callback.current(next.status === 'completed' && next.conclusion === 'success' && targets.every(p => next.artifacts.some(a => a.platform === p)))
        if (next.status !== 'completed') timer = setTimeout(poll, 10000)
      } catch (e) { if (!controller.signal.aborted) setError(e instanceof Error ? e.message : '状态读取失败，点击重新查询') }
    }
    void poll()
    return () => { controller.abort(); clearTimeout(timer) }
  }, [requestId, token, refresh, targets])
  async function download(file: Artifact) {
    setDownloading(file.id); setError('')
    try {
      const response = await fetch(`/api/builds/${requestId}/artifacts/${file.id}`, { headers: headers(), signal: AbortSignal.timeout(180000) })
      if (!response.ok) { await parse(response); return }
      const blob = await response.blob()
      const url = URL.createObjectURL(blob)
      const a = document.createElement('a'); a.href = url; a.download = `${file.name}.zip`; a.click()
      setTimeout(() => URL.revokeObjectURL(url), 60000)
    } catch (e) { setError(e instanceof Error ? e.message : '下载失败') } finally { setDownloading(null) }
  }
  const status = !job ? '等待提交' : job.status === 'completed' ? job.conclusion === 'success' ? '构建完成' : `构建未成功（${job.conclusion || '未知原因'}）` : job.status === 'in_progress' ? '正在打包' : '等待构建平台处理'
  return <div>
    <div className="wizard-build-lock"><div><strong>{verified ? '配置已验证，可以提交构建' : '请先返回完成文件检测'}</strong><p>只提交公开配置和公钥，私钥不上传。构建会消耗管理员的构建额度。</p></div></div>
    <div className="simple-field"><Label htmlFor="build-access-token">构建口令</Label><Input id="build-access-token" type="password" autoComplete="off" value={token} disabled={!!requestId || busy} onChange={e => setToken(e.target.value)} placeholder="输入管理员提供的构建口令" /></div>
    {!requestId && <Button className="wizard-full-button" disabled={!verified || !token.trim() || busy} onClick={() => void start()}>{busy ? '正在提交…' : '开始构建'}</Button>}
    <p role="status" className="simple-hint">{status}</p>
    {error && <p role="alert" className="simple-error">{error}</p>}
    {requestId && <Button variant="outline" onClick={() => setRefresh(n => n + 1)}>重新查询状态</Button>}
    {job?.artifacts.map(file => <div className="simple-result-file" key={file.id}><div><strong>{file.platform} 安装包</strong><p>压缩包包含安装文件与 SHA-256 校验信息 · {(file.size / 1048576).toFixed(1)} MB</p></div><Button variant="outline" disabled={downloading !== null} onClick={() => void download(file)}>{downloading === file.id ? '下载中…' : '下载安装包'}</Button></div>)}
    <p className="simple-hint">产物保留 7 天。macOS 为临时签名、未经公证；Windows 安装包未作代码签名。此处下载不等于发布客户端更新。</p>
  </div>
}
