export type Platform = 'windows' | 'android' | 'macos'
export interface BuildConfig {
  app_name: string
  logo_url: string
  avatar_url: string
  panel_type: string
  api_base_list: string[]
  api_prefix: string
  invite_url_base: string
  update_enabled: boolean
  platforms: Platform[]
  version: string
}
export const initialConfig: BuildConfig = {
  app_name: 'Litchi', logo_url: '', avatar_url: '', panel_type: 'xiao_v2board',
  api_base_list: [''], api_prefix: '/api/v1', invite_url_base: '',
  update_enabled: false, platforms: ['windows', 'android'], version: '1.0.0',
}
export function isHttps(value: string) {
  try { const url = new URL(value); return url.protocol === 'https:' && !!url.hostname && !url.username && !url.password } catch { return false }
}
export function validateConfig(c: BuildConfig) {
  const errors: Record<string, string> = {}
  const name = c.app_name.trim()
  if (!/^[\p{L}\p{N}_ .-]{2,24}$/u.test(name) || !/[\p{L}\p{N}]/u.test(name) || /^[.]|[.]$/.test(name) || name.includes('..') || /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?$/i.test(name)) errors.app_name = '名称需为 2–24 个字符，仅支持文字、数字、空格、点、下划线和连字符，不能使用系统保留文件名。'
  if (!isHttps(c.logo_url)) errors.logo_url = '请填写有效的 HTTPS 图标地址。'
  if (c.avatar_url && !isHttps(c.avatar_url)) errors.avatar_url = '请填写 HTTPS 地址，或保持为空。'
  if (!isHttps(c.api_base_list[0] || '')) errors.api_base_list = '请填写有效的主 API 地址，必须使用 HTTPS。'
  c.api_base_list.slice(1).forEach((url, i) => {
    if (!isHttps(url)) errors[`api-backup-${i}`] = url.trim() ? '请填写有效的 HTTPS 备用地址。' : '请填写备用地址，或移除此项。'
  })
  if (!c.platforms.length) errors.platforms = '请至少选择一个目标平台。'
  if (!/^\d+\.\d+\.\d+$/.test(c.version)) errors.version = '请使用 数字.数字.数字 格式。'
  return errors
}
export function normalizeConfig(c: BuildConfig): BuildConfig {
  return { ...c, app_name: c.app_name.trim(), version: c.version.trim(), logo_url: c.logo_url.trim(), avatar_url: c.avatar_url.trim(), invite_url_base: c.invite_url_base.trim(), api_prefix: c.api_prefix.trim().replace(/^([^/])/, '/$1'), api_base_list: [...new Set(c.api_base_list.map(url => url.trim().replace(/\/+$/, '')))] }
}
