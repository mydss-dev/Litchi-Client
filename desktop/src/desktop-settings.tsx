import {t,type LanguagePreference} from "./i18n";
import {useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {Segmented,PageHeader,CompactSelect} from "./ui";
export type ThemeMode="system"|"light"|"dark";
type Startup={enabled:boolean;silent:boolean};
export type UpdateCheck={status:"unconfigured"|"disabled"|"current"}|{status:"available";update:{version:string;changelog:string}};
type About={updates_configured:boolean;app_version:string;core_version:string|null;core_error:string|null};
type Props={visible:boolean;theme:ThemeMode;language:LanguagePreference;silentStart:boolean;trayAvailable:boolean;mixedPort:number|null;networkMode:"system"|"tun";networkBusy:boolean;dnsMode:"system"|"google"|"cloudflare";killSwitch:boolean;connectionDisabled:boolean;onDnsChange:(mode:"system"|"google"|"cloudflare")=>void;onKillSwitchChange:(enabled:boolean)=>void;autoUpdate:boolean;updateCheck:UpdateCheck|null;updateError:string;checkingUpdate:boolean;installingUpdate:boolean;onCheckUpdate:()=>void;onInstallUpdate:(version:string)=>void;installBlocked:boolean;onChanged:()=>void};
export function AvailableUpdate({check,error,busy,disabled,onInstall,inline=false}:{check:Extract<UpdateCheck,{status:"available"}>;error:string;busy:boolean;disabled:boolean;onInstall:(version:string)=>void;inline?:boolean}){
  return <section className={inline?"update-banner update-inline":"card update-banner"} aria-label={t("软件更新")}>
    <div><strong>{t("新版本可用")} · {check.update.version}</strong><p className="muted">{t("安装时将断开连接并退出客户端")}</p>{check.update.changelog&&<p className="update-changelog">{check.update.changelog}</p>}{error&&<p role="alert">{t(error)}</p>}</div>
    <button className="compact" disabled={busy||disabled} onClick={()=>onInstall(check.update.version)}>{busy?t("正在下载并校验…"):t("下载并安装")}</button>
  </section>;
}
export function DesktopSettings(p:Props) {
  const manualUpdateCheck=useRef(false),inlineUpdate=useRef<HTMLDivElement>(null);
  useEffect(()=>{
    if(!p.visible||p.checkingUpdate||!manualUpdateCheck.current)return;
    manualUpdateCheck.current=false;
    if(p.updateCheck?.status==="available")inlineUpdate.current?.scrollIntoView({block:"nearest"});
  },[p.visible,p.checkingUpdate,p.updateCheck]);
  const [startup,setStartup]=useState<Startup|null>(null),[about,setAbout]=useState<About|null>(null);
  const [startupError,setStartupError]=useState(""),[aboutError,setAboutError]=useState("");
  const [pending,setPending]=useState<Set<string>>(new Set()),[result,setResult]=useState<{text:string;error:boolean}|null>(null);
  const pendingRef=useRef(new Set<string>());
  useEffect(()=>{if(!result||result.error)return;const timer=window.setTimeout(()=>setResult(null),3500);return()=>clearTimeout(timer);},[result]);
  async function refreshStartup(){
    setStartupError("");
    try{setStartup(await invoke<Startup>("get_startup"));}
    catch(e){setStartup(null);setStartupError(String(e));}
  }
  async function refreshAbout(){
    setAboutError("");
    try{setAbout(await invoke<About>("about"));}
    catch(e){setAbout(null);setAboutError(String(e));}
  }
  useEffect(()=>{if(p.visible){void refreshStartup();void refreshAbout();}},[p.visible]);
  async function run(id:string,action:()=>Promise<void>){
    if(pendingRef.current.has(id))return;
    pendingRef.current.add(id);setPending(old=>new Set(old).add(id));setResult(null);
    try{await action();}catch(e){setResult({text:String(e),error:true});}
    finally{pendingRef.current.delete(id);setPending(old=>{const next=new Set(old);next.delete(id);return next;});p.onChanged();}
  }
  const silent=startup?.enabled?startup.silent:p.silentStart;
  function changeStartup(enabled:boolean,wantsSilent:boolean){
    void run("startup",async()=>{
      try{setStartup(await invoke<Startup>("set_startup",{enabled,silent:wantsSilent}));setResult({text:t("启动设置已保存"),error:false});}
      catch(e){await refreshStartup();throw e;}
    });
  }
  return <section className="settings-view" hidden={!p.visible}>
    <PageHeader title={t("设置")}/>
    <section className="card settings-card settings-system"><h2>{t("系统设置")}</h2>
      <label className="setting-row"><span>{t("开机启动")}</span><input type="checkbox" role="switch" checked={startup?.enabled===true} disabled={!startup||pending.has("startup")} onChange={e=>changeStartup(e.target.checked,silent)}/></label>
      <label className="setting-row"><span>{t("静默启动")}</span><input type="checkbox" role="switch" checked={silent} disabled={!startup||pending.has("startup")||(!p.trayAvailable&&!silent)} onChange={e=>changeStartup(startup?.enabled===true,e.target.checked)}/></label>
      {about?.updates_configured===true&&<label className="setting-row"><span>{t("自动检查更新")}</span><input role="switch" type="checkbox" checked={p.autoUpdate} disabled={pending.has("auto-update")} onChange={e=>{const enabled=e.target.checked;void run("auto-update",async()=>{await invoke("set_auto_update",{enabled});setResult({text:t("更新设置已保存"),error:false});});}}/></label>}
      {startupError&&<div className="setting-error"><span role="alert">{t(startupError)}</span><button className="secondary compact" onClick={()=>void refreshStartup()}>{t("重试")}</button></div>}
      {!p.trayAvailable&&<span className="muted">{t("系统托盘不可用，静默启动不会隐藏窗口。")}</span>}
    </section>
    <section className="card settings-card settings-appearance"><h2>{t("外观")}</h2>
      <div className="theme-row"><label>{t("主题")}</label><Segmented label={t("主题")} options={[{value:"system",label:t("跟随系统")},{value:"light",label:t("浅色")},{value:"dark",label:t("深色")}]} value={p.theme} disabled={pending.has("theme")} onChange={theme=>void run("theme",async()=>{await invoke("set_theme",{theme});setResult({text:t("主题已保存"),error:false});})}/></div><label className="setting-row"><span>{t("语言")}</span><CompactSelect aria-label={t("语言")} value={p.language} disabled={pending.has("language")} onChange={e=>{const language=e.target.value as LanguagePreference;void run("language",async()=>{await invoke("set_language",{language});setResult({text:"语言已保存",error:false});});}}><option value="system">{t("跟随系统")}</option><option value="zh_CN">简体中文</option><option value="zh_TW">繁體中文</option><option value="en">English</option></CompactSelect></label>
    </section>
    <section className="card settings-card settings-network"><h2>{t("网络")}</h2>
 <label className="setting-row"><span>DNS</span><CompactSelect aria-label="DNS" value={p.dnsMode} disabled={p.connectionDisabled} onChange={e=>p.onDnsChange(e.target.value as Props["dnsMode"])}><option value="system">{t("系统")}</option><option value="google">Google</option><option value="cloudflare">Cloudflare</option></CompactSelect></label>
 <label className="setting-row"><span>{t("断网保护")}</span><input role="switch" type="checkbox" checked={p.killSwitch} disabled={p.connectionDisabled} onChange={e=>p.onKillSwitchChange(e.target.checked)}/></label>
      <div className="setting-row"><span>{t("连接模式")}</span><span className="muted">{p.networkMode==="tun"?"TUN":t("系统代理")}{p.mixedPort!==null?" · "+p.mixedPort:""}</span></div>
      </section><div className="settings-side"><section className="card settings-card"><h2>{t("网络修复")}</h2>
      <div className="setting-row"><span>{t("系统代理修复")}</span><button className="secondary compact" disabled={p.networkBusy||pending.has("repair")} onClick={()=>void run("repair",async()=>{const text=await invoke<string>("repair_owned_proxy");setResult({text,error:false});})}>{pending.has("repair")?t("检查中…"):t("检查并修复")}</button></div>
    </section>
    <section className="card settings-card settings-about"><h2>{t("关于")}</h2>
      <dl className="data-grid"><div><dt>{t("应用版本")}</dt><dd>{about?.app_version??"—"}</dd></div><div><dt>{t("核心版本")}</dt><dd>{about?.core_version??"—"}</dd></div></dl>
      {about?.updates_configured===true?<>
      <div className="setting-row"><span>{t("软件更新")}</span><button className="secondary compact" disabled={p.checkingUpdate||p.installingUpdate} onClick={()=>{manualUpdateCheck.current=true;p.onCheckUpdate()}}>{p.checkingUpdate?t("检查中…"):t("检查更新")}</button></div>
      {p.updateCheck?.status==="available"&&<div ref={inlineUpdate}><AvailableUpdate check={p.updateCheck} error={p.updateError} busy={p.installingUpdate} disabled={p.installBlocked||p.checkingUpdate} onInstall={p.onInstallUpdate} inline/></div>}{p.updateCheck?.status==="current"&&<span className="muted" role="status">{t("已是最新版本")}</span>}{p.updateCheck?.status==="disabled"&&<span className="muted" role="status">{t("更新已关闭")}</span>}{p.updateError&&p.updateCheck?.status!=="available"&&<span role="alert">{t(p.updateError)}</span>}</>:about&&<div className="setting-row"><span>{t("软件更新")}</span><span className="muted">{t("预览更新渠道未配置")}</span></div>}
      {(aboutError||about?.core_error)&&<div className="setting-error"><span role="alert">{aboutError||about?.core_error}</span><button className="secondary compact" onClick={()=>void refreshAbout()}>{t("重试")}</button></div>}
    </section></div>
    {result&&<div className={"settings-toast "+(result.error?"error":"success")} role={result.error?"alert":"status"}>{t(result.text)}<button type="button" className="toast-close" aria-label={t("关闭通知")} onClick={()=>setResult(null)}>×</button></div>}
  </section>;
}
