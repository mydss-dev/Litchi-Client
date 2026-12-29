import {t,currentLocale,setLanguagePreference,useLocale,type LanguagePreference} from "./i18n";
import { useCallback,useEffect, useRef,useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./style.css";
import { AccountPanel } from "./account";
import { CommercePanel } from "./commerce";
import {AuthPanel,type LoginResult} from "./auth";
import {SupportPanel,LoginNotice} from "./support";
import {BenefitsPanel} from "./benefits";
import {SecurityPanel,type ResetResult} from "./security";

import {NodePicker,type Node,type DelayResult} from "./nodes";
import {DesktopSettings,type ThemeMode,type UpdateCheck} from "./desktop-settings";
import {NavIcon,type Page} from "./nav-icons";
type NetworkMode = "system" | "tun";
type ProxyMode = "rule" | "global" | "direct";
type DnsMode = "system" | "google" | "cloudflare";
type TrafficView={upload_bps:number|null;download_bps:number|null;session_bytes:number|null;connections:number};
type Preferences = {network_mode:NetworkMode;proxy_mode:ProxyMode;dns_mode:DnsMode;kill_switch:boolean;theme:ThemeMode;language:LanguagePreference;silent_start:boolean;auto_update:boolean};
type Status = { connected: boolean; selection:number|null; auto_node:number|null; preferences:Preferences; routing_mode:ProxyMode|null; settings_warning:string|null; traffic:TrafficView|null; connected_seconds:number|null; mode: NetworkMode | null; holding: boolean; kill_switch: boolean; tun_available: boolean; tray_available:boolean; mixed_port:number|null; message: string | null };
const disconnected: Status = {connected:false,selection:null,auto_node:null,preferences:{network_mode:"system",proxy_mode:"rule",dns_mode:"system",kill_switch:true,theme:"system",language:"system",silent_start:false,auto_update:true},routing_mode:null,settings_warning:null,traffic:null,connected_seconds:null,mode:null,holding:false,kill_switch:false,tun_available:false,tray_available:false,mixed_port:null,message:null};
function byteLabel(bytes:number|null|undefined,rate=false){
  if(bytes==null||!Number.isFinite(bytes)||bytes<0)return "—";
  const units=["B","KB","MB","GB","TB"];let v=bytes,i=0;
  while(v>=1024&&i<units.length-1){v/=1024;i++;}
  return new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:i?2:0}).format(v)+" "+units[i]+(rate?"/s":"");
}
function durationLabel(seconds:number|null){
  if(seconds===null)return "—";
  const h=Math.floor(seconds/3600),m=Math.floor((seconds%3600)/60),s=seconds%60;
  return [h,m,s].map(v=>String(v).padStart(2,"0")).join(":");
}
function App() {
  const locale=useLocale();
  const [page,setPage]=useState<Page>("connection");
  const [commerceBusy,setCommerceBusy]=useState(false);
  const [supportBusy,setSupportBusy]=useState(false);
  const [benefitsBusy,setBenefitsBusy]=useState(false);
  const [securityBusy,setSecurityBusy]=useState(false);
  const [securityResetting,setSecurityResetting]=useState(false);
  const [accountRevision,setAccountRevision]=useState(0);
  const onAccountChanged=useCallback(()=>setAccountRevision(r=>r+1),[]);

  const [nodes, setNodes] = useState<Node[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [testing,setTesting]=useState(false);
  const testAction=useRef(false),testCancelled=useRef(false);
  const [delays,setDelays]=useState<Record<number,DelayResult>>({});
  const [pending,setPending]=useState<Set<number>>(new Set());
  const [restoring,setRestoring]=useState(true);
  const [restoreFailed,setRestoreFailed]=useState(false);
  const [sessionError,setSessionError]=useState<string|null>(null);
  const [state, setState] = useState<Status>(disconnected);
  const [updateCheck,setUpdateCheck]=useState<UpdateCheck|null>(null);
  const [updateError,setUpdateError]=useState("");
  const [checkingUpdate,setCheckingUpdate]=useState(false);
  const [installingUpdate,setInstallingUpdate]=useState(false);
  const updateAction=useRef(false),autoChecked=useRef(false);
  const checkUpdate=useCallback(async()=>{
    if(updateAction.current)return;
    updateAction.current=true;setCheckingUpdate(true);setUpdateError("");
    try{setUpdateCheck(await invoke<UpdateCheck>("check_updates"));}
    catch(e){setUpdateCheck(null);setUpdateError(String(e));}
    finally{updateAction.current=false;setCheckingUpdate(false);}
  },[]);
  async function installUpdate(version:string){
    if(updateAction.current)return;
    updateAction.current=true;setInstallingUpdate(true);setUpdateError("");
    try{await invoke("install_update",{expectedVersion:version});}
    catch(e){setUpdateError(String(e));}
    finally{updateAction.current=false;setInstallingUpdate(false);}
  }
  const [statusKnown,setStatusKnown]=useState(false);
  const statusSequence=useRef(0), operationActive=useRef(false);
  const [error, setError] = useState("");
  const [nodeError,setNodeError]=useState<string|null>(null);
  const readStatus=useCallback(async()=>{
    const sequence=++statusSequence.current;
    try {
      const next=await invoke<Status>("status");
      if(sequence===statusSequence.current){setState(next);setStatusKnown(true);}
    }catch(e){
      if(sequence===statusSequence.current){setStatusKnown(false);setState(prev=>({...prev,message:t("无法读取本地连接状态")}));}
      throw e;
    }
  },[]);
  useEffect(()=>{
    const read=()=>void readStatus().catch(()=>{});
    read();
    const timer=window.setInterval(read,1500);
    return ()=>{clearInterval(timer);statusSequence.current++;};
  },[readStatus]);
  useEffect(()=>{
    if(statusKnown&&state.preferences.auto_update&&!autoChecked.current){autoChecked.current=true;void checkUpdate();}
  },[statusKnown,state.preferences.auto_update,checkUpdate]);
  useEffect(()=>{setDelays({});setPending(new Set())},[nodes]);
  useEffect(()=>{document.documentElement.dataset.theme=state.preferences.theme;},[state.preferences.theme]);
  useEffect(()=>{setLanguagePreference(state.preferences.language);},[state.preferences.language]);
  useEffect(()=>{void invoke("set_tray_locale",{locale}).catch(e=>setError(String(e)));},[locale]);
  async function testNodes(ids:number[]){
    if(testAction.current||busy||securityResetting||state.holding||state.message)return;
    testAction.current=true;testCancelled.current=false;setTesting(true);setPending(new Set(ids));setError("");
    let unlisten:(()=>void)|undefined;
    try{
      unlisten=await listen<DelayResult[]>("node-delays",event=>{
        if(testCancelled.current){void invoke("cancel_node_probe").catch(()=>{});return;}
        setDelays(old=>({...old,...Object.fromEntries(event.payload.map(v=>[v.id,v]))}));
        setPending(old=>{const next=new Set(old);for(const v of event.payload)next.delete(v.id);return next});
      });
      if(!testCancelled.current)await invoke<boolean>("test_node_delays",{ids});
    }catch(e){setError(String(e));}
    finally{unlisten?.();setPending(new Set());setTesting(false);testAction.current=false;}
  }
  async function operation(action: () => Promise<void>) {
    if(operationActive.current)return;
    operationActive.current=true;setBusy(true);setError("");
    statusSequence.current++;
    try { await action(); await readStatus(); }
    catch(e) {setError(String(e));try{await readStatus();}catch{/* preserve the explicit error */}}
    finally{operationActive.current=false;setBusy(false);}
  }
  function applyReset(result:ResetResult) {
    setNodes(result.nodes);setNodeError(result.node_error);onAccountChanged();void readStatus().catch(()=>{});
  }
  function applyLogin(result:LoginResult) {
    setPage("connection");
    setError("");
    setNodes(result.nodes);setNodeError(result.node_error);void readStatus().catch(()=>{});
    setSessionError(result.session_error);
    setRestoreFailed(false);
  }
  async function restore() {
    setRestoring(true);setError("");setRestoreFailed(false);
    try {
      const result=await invoke<LoginResult|null>("restore_session");
      if(result)applyLogin(result);
    }catch(e){setError(String(e));setRestoreFailed(true);}
    finally{setRestoring(false);}
  }
  useEffect(()=>{void restore()},[]);
  const networkMode=state.connected&&state.mode?state.mode:state.preferences.network_mode;
  const killSwitch=state.connected?state.kill_switch:state.preferences.kill_switch;
  const settingsDisabled=!statusKnown||busy||testing||securityResetting||state.holding||!!state.message;
  const nav:readonly [Page,string][]=[["connection",t("连接")],["commerce",t("套餐与订单")],["benefits",t("权益与邀请")],["security",t("账户与安全")],["support",t("帮助与工单")],["settings",t("设置")]];
  return <main className={"app-shell "+(nodes===null?"signed-out":"")}>
    <header className="app-sidebar"><div className="brand-lockup"><span className="brand">Litchi</span><span className="preview">{t("Windows 预览")}</span></div>{nodes!==null&&<nav className="desktop-nav" aria-label={t("主导航")}>{nav.map(([id,title])=><button type="button" key={id} aria-current={page===id?"page":undefined} onClick={()=>setPage(id)}><NavIcon page={id}/><span>{title}</span></button>)}</nav>}</header>
    <div className="page-content">
    {updateCheck?.status==="available"&&<section className="card update-banner" aria-label={t("软件更新")}>
      <div><strong>{t("新版本可用")} · {updateCheck.update.version}</strong><p className="muted">{t("安装时将断开连接并退出客户端")}</p>{updateCheck.update.changelog&&<p className="update-changelog">{updateCheck.update.changelog}</p>}{updateError&&<p role="alert">{t(updateError)}</p>}</div>
      <button className="compact" disabled={installingUpdate||checkingUpdate||busy||testing||commerceBusy||supportBusy||benefitsBusy||securityBusy||securityResetting} onClick={()=>void installUpdate(updateCheck.update.version)}>{installingUpdate?t("正在下载并校验…"):t("下载并安装")}</button>
    </section>}

    {restoring?<section className="login card" role="status">{t("正在恢复登录…")}</section>:nodes === null ? <AuthPanel onLogin={applyLogin} onRestore={()=>void restore()} restoreFailed={restoreFailed}/> : <><section className="workspace" hidden={page!=="connection"}>
      <div className="card connection">
        <p className="eyebrow">{networkMode==="tun"?"TUN":t("系统代理")}</p>
        <h1>{state.holding?t("断网保护中"):state.connected?t("已连接"):state.message?t("连接异常"):t("未连接")}</h1>
        <div className="current-node"><span className="muted">{t("当前节点")}</span><strong>{state.connected&&state.selection===null?t("节点状态未确认"):state.selection===0?(t("自动选择")+(state.connected&&state.auto_node!==null&&nodes.some(n=>n.id===state.auto_node)?" · "+nodes.find(n=>n.id===state.auto_node)?.name:"")):nodes.find(n=>n.id===state.selection)?.name??t("未选择")}</strong></div>
        <button disabled={(!statusKnown&&!state.connected&&!state.holding&&!state.message) || busy || securityResetting || (testing&&!state.connected&&!state.holding&&!state.message) || (state.selection===null&&!state.connected&&!state.holding&&!state.message)} onClick={()=>void operation(async()=> {
          if(state.connected || state.holding || state.message) await invoke("disconnect");
          else await invoke("connect");
        })}>{busy?t("处理中…"):state.connected?t("断开连接"):state.holding?t("解除断网保护"):state.message?t("清理连接"):t("连接")}</button>
        <dl className="data-grid local-traffic" aria-label={t("本地连接统计")}>
          <div><dt>{t("下载")}</dt><dd>{byteLabel(state.traffic?.download_bps,true)}</dd></div>
          <div><dt>{t("上传")}</dt><dd>{byteLabel(state.traffic?.upload_bps,true)}</dd></div>
          <div><dt title={t("本地已统计流量，不是套餐计费流量")}>{t("本次流量")}</dt><dd>{byteLabel(state.traffic?.session_bytes)}</dd></div>
          <div><dt>{t("活动连接")}</dt><dd>{state.traffic?.connections??"—"}</dd></div>
        </dl>
        {state.connected&&<span className="muted connection-duration">{t("连接时长 ")}{durationLabel(state.connected_seconds)}</span>}
        <div className="connection-mode-grid">
        <label>{t("连接模式")}<select aria-label={t("连接模式")} value={networkMode} disabled={settingsDisabled} onChange={e=>void operation(()=>invoke("switch_network",{mode:e.target.value as NetworkMode,killSwitch}))}>
          <option value="system">{t("系统代理")}</option>
          <option value="tun" disabled={!state.tun_available}>TUN{state.tun_available?"":t("（安全安装后可用）")}</option>
        </select></label>
        <label>{t("代理模式")}<select aria-label={t("代理模式")} value={state.connected?state.routing_mode??"":state.preferences.proxy_mode} disabled={settingsDisabled||(state.connected&&state.routing_mode===null)} onChange={e=>void operation(()=>invoke("set_routing_mode",{mode:e.target.value as ProxyMode}))}>
          {state.connected&&state.routing_mode===null&&<option value="">{t("未确认")}</option>}
          <option value="rule">{t("规则")}</option><option value="global">{t("全局")}</option><option value="direct">{t("直连")}</option>
        </select></label>
        </div>
        <label>DNS<select aria-label="DNS" value={state.preferences.dns_mode} disabled={settingsDisabled} onChange={e=>void operation(()=>invoke("set_dns_mode",{mode:e.target.value as DnsMode}))}>
          <option value="system">{t("系统")}</option><option value="google">Google</option><option value="cloudflare">Cloudflare</option>
        </select></label>
        <label className="toggle-row" title={networkMode==="system"?t("仅保护使用系统代理的应用"):t("TUN 防泄漏保护")}><span>{t("断网保护")}</span><input role="switch" type="checkbox" checked={killSwitch} disabled={settingsDisabled} onChange={e=>void operation(()=>invoke("switch_network",{mode:networkMode,killSwitch:e.target.checked}))}/></label>
        {nodeError&&<div role="status">{t(nodeError)}</div>}
        <div className="button-row">
        <button className="secondary" disabled={busy||testing||securityResetting||state.connected||state.holding||!!state.message} onClick={()=>void operation(async()=>{const updated=await invoke<Node[]>("refresh_nodes");setNodes(updated);setNodeError(null);})}>{t("刷新节点")}</button>
        <button className="secondary" disabled={busy||testing||securityBusy||commerceBusy||supportBusy||benefitsBusy||state.connected||state.holding||!!state.message} onClick={()=>void operation(async()=>{const warning=await invoke<string|null>("logout");setNodes(null);setSessionError(warning);})}>{t("退出登录")}</button>
        </div>
      </div>
      <div className="account-stack"><NodePicker nodes={nodes} selected={state.selection} disabled={settingsDisabled} testing={testing} results={delays} pending={pending} onChoose={id=>void operation(()=>invoke("select_node",{id}))} onTest={ids=>void testNodes(ids)} onCancel={()=>{testCancelled.current=true;void invoke("cancel_node_probe").catch(e=>setError(String(e)))}}/><AccountPanel revision={accountRevision}/></div>
    </section><CommercePanel visible={page==="commerce"} onBusy={setCommerceBusy} onAccountChanged={onAccountChanged}/><SupportPanel visible={page==="support"} onBusy={setSupportBusy}/><BenefitsPanel visible={page==="benefits"} onBusy={setBenefitsBusy} onAccountChanged={onAccountChanged}/><SecurityPanel visible={page==="security"} networkBusy={busy||testing} onBusy={setSecurityBusy} onResetting={setSecurityResetting} onReset={applyReset}/><DesktopSettings visible={page==="settings"} theme={state.preferences.theme} language={state.preferences.language} silentStart={state.preferences.silent_start} trayAvailable={state.tray_available} mixedPort={state.mixed_port} networkMode={networkMode} networkBusy={busy||testing||securityResetting} autoUpdate={state.preferences.auto_update} updateCheck={updateCheck} updateError={updateError} checkingUpdate={checkingUpdate} installingUpdate={installingUpdate} onCheckUpdate={()=>void checkUpdate()} onChanged={()=>void readStatus().catch(()=>{})}/><LoginNotice/></>}
    {(error || state.message) && <div role="alert" className="notice">{t(error || state.message || "")}</div>}
    {sessionError&&<div role="status" className="notice">{t(sessionError)}</div>}
    {state.settings_warning&&state.settings_warning!==error&&<div role="status" className="notice">{t(state.settings_warning)}</div>}
    </div>
  </main>;
}
createRoot(document.getElementById("root")!).render(<App/>);
