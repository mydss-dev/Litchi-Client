import {t,currentLocale,setLanguagePreference,useLocale,type LanguagePreference} from "./i18n";
import { useCallback,useEffect, useRef,useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./style.css";
import "./platform.css";
import {initialPlatform,type ClientPlatform} from "./platform";
import { CommercePanel } from "./commerce";
import {AuthPanel,type LoginResult,type PanelFeatures} from "./auth";
import {SupportPanel,LoginNotice,HomeNotice} from "./support";
import {BenefitsPanel} from "./benefits";
import {SecurityPanel,type ResetResult} from "./security";

import {NodePicker,DelayBadge,type Node,type DelayResult} from "./nodes";
import {AvailableUpdate,DesktopSettings,type ThemeMode,type UpdateCheck} from "./desktop-settings";
import {NavIcon,type Page} from "./nav-icons";
import {Icon,Segmented} from "./ui";
import {TitleBar} from "./titlebar";
import {NodeIdentity} from "./region";
import {AccountDashboard,useAccountRefresh} from "./account";
import {ToastHost,showToast,dismissToast} from "./toast";
type NetworkMode = "system" | "tun";
type ProxyMode = "rule" | "global" | "direct";
type DnsMode = "system" | "google" | "cloudflare";
type TrafficView={upload_bps:number|null;download_bps:number|null;session_bytes:number|null;connections:number};
type Preferences = {network_mode:NetworkMode;proxy_mode:ProxyMode;dns_mode:DnsMode;kill_switch:boolean;theme:ThemeMode;language:LanguagePreference;silent_start:boolean;auto_update:boolean};
type ExitInfo={ipv4:string|null;ipv6:string|null;country:string|null;region:string|null;city:string|null;ipv4_error:string|null;ipv6_error:string|null;location_error:string|null};
function locationLabel(v:ExitInfo|null){
 if(!v)return "";
 let country=v.country||"";
 if(country)try{country=new Intl.DisplayNames([currentLocale()],{type:"region"}).of(country)||country}catch{/* use provider country code */}
 if(v.country==="HK"&&currentLocale()==="zh-CN")country="中国香港";
 if(v.country==="HK"&&currentLocale()==="zh-TW")country="中國香港";
 const place=[country,v.region,v.city].filter(Boolean).filter((x,i,a)=>a.indexOf(x)===i);
 // Hong Kong city and region typically duplicate the country label.
 if(v.country==="HK")return [country,...place.slice(1).filter(x=>!/^Hong Kong$|^香港$/i.test(x||""))].join(" · ");
 return place.join(" · ");
}
type Status = { platform?:ClientPlatform; connected: boolean; selection:number|null; auto_node:number|null; preferences:Preferences; routing_mode:ProxyMode|null; settings_warning:string|null; traffic:TrafficView|null; connected_seconds:number|null; mode: NetworkMode | null; holding: boolean; kill_switch: boolean; tun_available: boolean; tray_available:boolean; mixed_port:number|null; message: string | null; session_invalid:string|null; preparing_tun:boolean; installing_update:boolean; exit_verified:boolean|null; exit_probe_error:string|null; exit_revision:number; preparation_cancelled:boolean; protection_confirmed:boolean };
const disconnected: Status = {connected:false,selection:null,auto_node:null,preferences:{network_mode:"system",proxy_mode:"rule",dns_mode:"system",kill_switch:true,theme:"system",language:"system",silent_start:false,auto_update:true},routing_mode:null,settings_warning:null,traffic:null,connected_seconds:null,mode:null,holding:false,kill_switch:false,tun_available:false,tray_available:false,mixed_port:null,message:null,session_invalid:null,preparing_tun:false,installing_update:false,exit_verified:null,exit_probe_error:null,exit_revision:0,preparation_cancelled:false,protection_confirmed:false};
function dataSize(bytes:number|null|undefined,rate=false){
  if(bytes==null||!Number.isFinite(bytes)||bytes<0)return "—";
  const units=["B","KB","MB","GB","TB"];let value=bytes,i=0;
  while(value>=1024&&i<units.length-1){value/=1024;i++}
  return new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:i?1:0}).format(value)+" "+units[i]+(rate?"/s":"");
}
function durationLabel(seconds:number|null){
  if(seconds===null)return "—";
  const h=Math.floor(seconds/3600),m=Math.floor((seconds%3600)/60),s=seconds%60;
  return [h,m,s].map(v=>String(v).padStart(2,"0")).join(":");
}
function App() {
  const locale=useLocale();
  const [page,setPage]=useState<Page>("connection");
  const [exitSnapshot,setExitSnapshot]=useState<{key:string;info:ExitInfo|null;error:string}|null>(null),[exitRevision,setExitRevision]=useState(0);
  const exitInFlight=useRef<Promise<ExitInfo>|null>(null);
  const [expanded,setExpanded]=useState(true),[pendingOrders,setPendingOrders]=useState<string[]|null>(null),[pendingOrderError,setPendingOrderError]=useState(""),[dismissedOrders,setDismissedOrders]=useState<Set<string>>(()=>new Set());
  const pendingOrderCount=pendingOrders?.length??null;
  const showPendingOrders=pendingOrders?.some(id=>!dismissedOrders.has(id))??false;
  const [commerceBusy,setCommerceBusy]=useState(false);
  const [supportBusy,setSupportBusy]=useState(false);
  const [benefitsBusy,setBenefitsBusy]=useState(false);
  const [securityBusy,setSecurityBusy]=useState(false);
  const [securityResetting,setSecurityResetting]=useState(false);
  const [accountRevision,setAccountRevision]=useState(0);
  const onAccountChanged=useCallback(()=>setAccountRevision(r=>r+1),[]);
  const [nodes, setNodes] = useState<Node[] | null>(null);
  const [features,setFeatures]=useState<PanelFeatures|null>(null);
  const [accountSessionEpoch,setAccountSessionEpoch]=useState(0);
  const sessionEpoch=useRef(0);
  const [nodeRevision,setNodeRevision]=useState(0),[appliedNodeRevision,setAppliedNodeRevision]=useState(0),[nodeSyncFailed,setNodeSyncFailed]=useState(false);
  const lastEntitlement=useRef<{epoch:number;fingerprint:string;used:number}|null>(null);
  const requestNodeSync=useCallback(()=>{setNodeSyncFailed(false);setNodeRevision(r=>r+1)},[]);
  const account=useAccountRefresh(nodes===null?null:accountSessionEpoch,accountRevision);
  const homeAccount=account.value,homeAccountError=account.error;
  const eligibleAccount=homeAccount===null?null:!homeAccount.banned&&homeAccount.quota_bytes>0&&homeAccount.uploaded_bytes+homeAccount.downloaded_bytes<homeAccount.quota_bytes&&(homeAccount.expired_at===null||homeAccount.expired_at>Date.now()/1000)&&homeAccount.plan_id!==null;
  const pendingNodeSync=nodeRevision!==appliedNodeRevision;
  // Compare entitlements, not every byte or wallet change. Actual confirmed
  // purchases/redemptions also invalidate the profile even if totals match.
  useEffect(()=>{
    if(nodes===null){lastEntitlement.current=null;return;}
    if(!homeAccount||homeAccountError)return;
    const fingerprint=JSON.stringify([homeAccount.plan_id,homeAccount.quota_bytes,homeAccount.expired_at,homeAccount.device_limit,homeAccount.speed_limit,eligibleAccount]);
    const previous=lastEntitlement.current;
    const used=homeAccount.uploaded_bytes+homeAccount.downloaded_bytes;
    lastEntitlement.current={epoch:accountSessionEpoch,fingerprint,used};
    if(previous?.epoch===accountSessionEpoch&&(previous.fingerprint!==fingerprint||used<previous.used)||(!previous&&eligibleAccount===true&&nodes.length===0))requestNodeSync();
  },[homeAccount,homeAccountError,eligibleAccount,nodes,accountSessionEpoch,requestNodeSync]);

  const [busy, setBusy] = useState(false);
  const [testing,setTesting]=useState(false);
  const testAction=useRef(false),testCancelled=useRef(false);
  const [delays,setDelays]=useState<Record<number,DelayResult>>({});
  const [pending,setPending]=useState<Set<number>>(new Set());
  const [restoring,setRestoring]=useState(true);
  const [restoreFailed,setRestoreFailed]=useState(false);
  const [sessionError,setSessionError]=useState<string|null>(null);
  const [state, setState] = useState<Status>(disconnected);
  const platform=state.platform??initialPlatform;
  const mobile=platform==="android";
  useEffect(()=>{document.documentElement.dataset.platform=platform;},[platform]);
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
    if(updateAction.current||busy||testing||securityBusy||commerceBusy||supportBusy||benefitsBusy||securityResetting)return;
    updateAction.current=true;setInstallingUpdate(true);setUpdateError("");
    try{await invoke("install_update",{expectedVersion:version});}
    catch(e){setUpdateError(String(e));}
    finally{updateAction.current=false;setInstallingUpdate(false);}
  }
  const [statusKnown,setStatusKnown]=useState(false);
  const statusSequence=useRef(0), operationActive=useRef(false),statusInFlight=useRef<Promise<void>|null>(null);
  const [error, setError] = useState("");
  const [nodeError,setNodeError]=useState<string|null>(null);
  const readStatus=useCallback(async()=>{
    // An explicit post-action read waits for any older read, then obtains a
    // fresh snapshot. Background timer ticks never queue or supersede a read.
    while(statusInFlight.current)await statusInFlight.current.catch(()=>{});
    const sequence=++statusSequence.current;
    const request=(async()=>{
      try {
        const next=await invoke<Status>("status");
        if(sequence===statusSequence.current){setState(next);setStatusKnown(true);}
      }catch(e){
        if(sequence===statusSequence.current){setStatusKnown(false);setState(prev=>({...prev,message:t("无法读取本地连接状态")}));}
        throw e;
      }
    })();
    statusInFlight.current=request;
    try{await request;}finally{if(statusInFlight.current===request)statusInFlight.current=null;}
  },[]);
  useEffect(()=>{
    const read=()=>{if(!statusInFlight.current)void readStatus().catch(()=>{});};
    read();
    const timer=window.setInterval(read,1500);
    return ()=>{clearInterval(timer);statusSequence.current++;};
  },[readStatus]);
  useEffect(()=>{
    if(platform==="windows"&&statusKnown&&state.preferences.auto_update&&!autoChecked.current){autoChecked.current=true;void checkUpdate();}
  },[platform,statusKnown,state.preferences.auto_update,checkUpdate]);
  useEffect(()=>{setDelays({});setPending(new Set())},[nodes]);
  useEffect(()=>{document.documentElement.dataset.theme=state.preferences.theme;},[state.preferences.theme]);
  useEffect(()=>{setLanguagePreference(state.preferences.language);},[state.preferences.language]);
  useEffect(()=>{if(!mobile)void invoke("set_tray_locale",{locale}).catch(e=>setError(String(e)));},[locale,mobile]);
  async function testNodes(ids:number[]){
    if(testAction.current||busy||securityResetting||installingUpdate||state.installing_update||state.preparing_tun||state.holding||state.message||pendingNodeSync)return;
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
  async function operation(action: () => Promise<void>, success?:string) {
    if(operationActive.current)return;
    operationActive.current=true;setBusy(true);setError("");
    statusSequence.current++;
    try { await action(); await readStatus(); if(success)showToast(success,"success"); }
    catch(e) {setError(String(e));showToast(String(e),"error");try{await readStatus();}catch{/* preserve the explicit error */}}
    finally{operationActive.current=false;setBusy(false);}
  }
  function applyReset(result:ResetResult) {
    setNodes(result.nodes);setNodeError(result.node_error);setAppliedNodeRevision(nodeRevision);setNodeSyncFailed(false);onAccountChanged();void readStatus().catch(()=>{});
  }
  function clearSignedIn(message:string|null){
    sessionEpoch.current++;
    dismissToast();
    testCancelled.current=true;
    setNodes(null);setFeatures(null);setNodeError(null);setSessionError(message);
    setPendingOrders(null);setDismissedOrders(new Set());setPendingOrderError("");
    setNodeRevision(0);setAppliedNodeRevision(0);setNodeSyncFailed(false);
    lastEntitlement.current=null;setPage("connection");setRestoreFailed(false);
    setAccountSessionEpoch(v=>v+1);
  }
  async function refreshNodeProfile(revision:number){
    const epoch=sessionEpoch.current;
    try{
      const updated=await invoke<{nodes:Node[];node_error:string|null}>("refresh_nodes");
      if(epoch!==sessionEpoch.current)return;
      setNodes(updated.nodes);setNodeError(updated.node_error);setAppliedNodeRevision(revision);setNodeSyncFailed(false);
    }catch(e){
      if(epoch===sessionEpoch.current){setNodeError(String(e));setNodeSyncFailed(true);}
      throw e;
    }
  }
  // An entitlement change never swaps the profile while a core owns an
  // active connection. Refresh once it is safely disconnected; failure
  // leaves the old snapshot visible but prevents another connection until
  // the refresh can be confirmed. No retry loop and no silent empty list.
  useEffect(()=>{
    if(nodes===null||!pendingNodeSync||nodeSyncFailed||!statusKnown||state.connected||state.holding||state.message||state.session_invalid||state.preparing_tun||state.installing_update||busy||testing||securityResetting||installingUpdate)return;
    void operation(()=>refreshNodeProfile(nodeRevision));
  },[nodes,pendingNodeSync,nodeRevision,nodeSyncFailed,statusKnown,state.connected,state.holding,state.message,state.session_invalid,state.preparing_tun,state.installing_update,busy,testing,securityResetting,installingUpdate]);
  // Native verifies explicit authentication errors and clears the exact
  // matching session. Ordinary transport errors must not sign out locally.
  useEffect(()=>{
    if(!state.session_invalid||nodes===null)return;
    clearSignedIn(state.session_invalid);
  },[state.session_invalid,nodes]);
  useEffect(()=>{
    if(nodes===null)return;
    let checking=false,active=true;
    const check=async()=>{if(!active||checking)return;checking=true;try{await invoke("check_session");}catch{/* native classifies explicit invalidation; other errors retain session */}finally{checking=false;if(active)void readStatus().catch(()=>{});}};
    const timer=window.setInterval(()=>void check(),60000);
    window.addEventListener("focus",check);
    return()=>{active=false;clearInterval(timer);window.removeEventListener("focus",check)};
  },[nodes===null,accountSessionEpoch,readStatus]);
  function applyLogin(result:LoginResult) {
    dismissToast();
    sessionEpoch.current++;
    statusSequence.current++;
    setState(prev=>({...prev,session_invalid:null}));
    setFeatures(result.features);
    lastEntitlement.current=null;
    setNodeRevision(0);setAppliedNodeRevision(0);setNodeSyncFailed(false);
    setAccountSessionEpoch(v=>v+1);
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
  useEffect(()=>{
    if(nodes===null){setPendingOrders(null);setDismissedOrders(new Set());setPendingOrderError("");return;}
    if(page!=="connection"||(!features?.orders&&!features?.shop&&!features?.wallet))return;
    let active=true,reading=false;
    const read=async()=>{
      if(reading)return;reading=true;
      try{
        const rows=await invoke<{status:number;trade_no:string}[]>("orders");
        if(!active)return;
        // Dismissal is limited to the exact unpaid orders visible at the time.
        const ids=[...new Set(rows.filter(r=>r.status===0).map(r=>r.trade_no))];
        setPendingOrders(ids);
        setDismissedOrders(old=>new Set([...old].filter(id=>ids.includes(id))));
        setPendingOrderError("");
      }catch(e){if(active)setPendingOrderError(String(e));}
      finally{reading=false;}
    };
    void read();const timer=window.setInterval(read,30000);return()=>{active=false;clearInterval(timer)};
  },[nodes,page,accountRevision,features]);
  const lastConnected=useRef(false);
  useEffect(()=>{if(lastConnected.current!==state.connected){lastConnected.current=state.connected;setExpanded(!state.connected)}},[state.connected]);
  const exitKey=nodes!==null&&statusKnown&&state.connected&&!state.holding&&!state.message&&(mobile||state.mixed_port!==null)?[state.mixed_port,state.selection,state.auto_node,state.routing_mode,state.mode,state.exit_revision??0,exitRevision].join(":"):"";
  useEffect(()=>{
    setExitSnapshot(null);
    if(!exitKey)return;
    // Refresh the actual egress while the core is still running: local
    // readiness alone does not prove that the remote node is reachable.
    // A changed connection or manual retry is a new key; an obsolete
    // request may finish but cannot publish into the new path.
    let active=true,timer:number|undefined;
    const check=async()=>{
      while(exitInFlight.current){
        await exitInFlight.current.catch(()=>{});
        if(!active)return;
      }
      if(!active)return;
      const request=invoke<ExitInfo>("exit_information");
      exitInFlight.current=request;
      let verified=false;
      try{
        const info=await request;
        verified=!!(info.ipv4||info.ipv6);
        if(active)setExitSnapshot({key:exitKey,info,error:""});
      }catch(e){
        if(active)setExitSnapshot({key:exitKey,info:null,error:String(e)});
      }finally{
        if(exitInFlight.current===request)exitInFlight.current=null;
        // A slow probe never overlaps itself. Failed paths retry sooner,
        // but no probe changes proxy settings or automatically disconnects.
        if(active)timer=window.setTimeout(()=>void check(),verified?120000:30000);
      }
    };
    void check();
    return()=>{active=false;if(timer!==undefined)window.clearTimeout(timer)};
  },[exitKey]);
  // Never render an old node's successful IP in the frame after a switch.
  const exitCurrent=exitKey!==""&&exitSnapshot?.key===exitKey?exitSnapshot:null;
  const exitInfo=exitCurrent?.info??null,exitError=exitCurrent?.error??"";
  const exitLoading=!!exitKey&&!exitCurrent;
  const infoValue=(value:string|null|undefined)=>!state.connected?"—":exitLoading?t("检测中"):value||t("未检测到");
  const verifiedExit=!!exitCurrent&&!exitError&&!!(exitInfo?.ipv4||exitInfo?.ipv6);
  const failedExit=!!exitCurrent&&!verifiedExit;
  const connectionStatusLabel=!statusKnown?t("正在读取连接状态…"):state.holding?(state.protection_confirmed===false?t("断网保护未确认"):t("断网保护中")):state.message?t("连接异常"):state.connected?(verifiedExit?t("已连接"):failedExit?t("出口检测失败"):t("出口检测中")):t("未连接");
  const networkMode=mobile?"tun":state.connected&&state.mode?state.mode:state.preferences.network_mode;
  const killSwitch=platform==="windows"?(state.connected?state.kill_switch:state.preferences.kill_switch):state.kill_switch;
  const settingsDisabled=!statusKnown||busy||testing||securityResetting||installingUpdate||state.installing_update||state.preparing_tun||state.holding||!!state.message||!!state.session_invalid;
  const nav:readonly [Page,string][]=[["connection",t("连接")],["nodes",t("节点")],...(features?.shop?[["commerce",t("套餐")] as [Page,string]]:[]),["account",t(mobile?"我的":"账户")],...(!mobile?[["settings",t("设置")] as [Page,string]]:[])];
  const accountModals:Page[]=["recharge","withdraw","transfer","security","password",...(!features?.shop?["gift" as Page]:[])];
  const accountPages:Page[]=["account",...(mobile?["settings" as Page]:[]),"orders","recharge","benefits","withdraw","transfer","security","password","telegram","traffic","support",...(!features?.shop?["gift" as Page]:[])];
  const currentNode=nodes?.find(n=>n.id===(state.selection===0?state.auto_node:state.selection));
  const currentNodeName=state.selection===0?t("自动选择")+(currentNode?" · "+currentNode.name:""):currentNode?.name??(state.connected?t("节点状态未确认"):t("未选择"));
  const connectLabel=busy?t("处理中…"):state.connected?t("断开连接"):state.holding?t("解除断网保护"):state.message?t("清理连接"):t("连接");
  const canLogout=!busy&&!testing&&!securityBusy&&!commerceBusy&&!supportBusy&&!benefitsBusy&&!installingUpdate&&!state.installing_update&&!state.preparing_tun&&!state.connected&&!state.holding&&!state.message;
  return <main className={"app-shell platform-"+platform+" "+(nodes===null?"signed-out":"")}>{platform!=="android"&&<TitleBar platform={platform} theme={state.preferences.theme} language={state.preferences.language} disabled={!statusKnown||busy||installingUpdate||state.installing_update} onTheme={theme=>void operation(()=>invoke("set_theme",{theme}),"主题已保存")} onLanguage={language=>void operation(()=>invoke("set_language",{language}),"语言已保存")}/>}<ToastHost/>
    {nodes!==null&&<header className="app-sidebar"><nav className="desktop-nav" aria-label={t("主导航")}>{nav.map(([id,title])=><button type="button" key={id} disabled={installingUpdate||state.installing_update} aria-current={(id==="account"?accountPages.includes(page):id==="commerce"?page==="commerce"||page==="gift":page===id)?"page":undefined} onClick={()=>setPage(id)}><NavIcon page={id}/><span>{title}</span></button>)}</nav></header>}
    <div className={"page-content "+(nodes!==null&&page==="connection"?"home-content":"")} aria-busy={installingUpdate||state.installing_update} inert={installingUpdate||state.installing_update}>
    {updateCheck?.status==="available"&&(nodes===null||page!=="settings"&&page!=="connection")&&<AvailableUpdate check={updateCheck} error={updateError} busy={installingUpdate} disabled={checkingUpdate||busy||testing||commerceBusy||supportBusy||benefitsBusy||securityBusy||securityResetting} onInstall={version=>void installUpdate(version)}/>}
    {restoring?<section className="restore-screen" role="status" aria-live="polite"><div className="restore-mark"><Icon name="leaf" size={42}/></div><strong>Litchi</strong><span>{t("正在恢复登录…")}</span></section>:nodes === null ? <div className="auth-layout"><div className="auth-brand"><Icon name="leaf" size={48}/><strong>Litchi</strong><span>{platform==="android"?"Android":platform==="macos"?"macOS":"Windows"}</span></div><AuthPanel onLogin={applyLogin} onRestore={()=>void restore()} restoreFailed={restoreFailed}/></div> : <>
    <section className="connection-home" hidden={page!=="connection"}>
      <div className="home-notices"><HomeNotice visible={page==="connection"} update={updateCheck?.status==="available"?{version:updateCheck.update.version,busy:installingUpdate,content:<AvailableUpdate check={updateCheck} error={updateError} busy={installingUpdate} disabled={checkingUpdate||busy||testing||commerceBusy||supportBusy||benefitsBusy||securityBusy||securityResetting} onInstall={version=>void installUpdate(version)} inline/>}:undefined}/>
        {showPendingOrders&&pendingOrderCount!==null&&pendingOrderCount>0&&<div className="home-banner"><Icon name="wallet"/><strong>{currentLocale()==="en-US"?pendingOrderCount+" unpaid "+(pendingOrderCount===1?"order":"orders"):currentLocale()==="zh-TW"?"有 "+pendingOrderCount+" 筆未付款訂單":"有 "+pendingOrderCount+" 笔未支付订单"}</strong><button className="text-link" onClick={()=>setPage("orders")}>{t("继续支付")} <Icon name="chevron" size={15}/></button><button className="icon-button" aria-label={t("关闭")} onClick={()=>setDismissedOrders(old=>new Set([...old,...(pendingOrders??[])]))}><Icon name="close" size={16}/></button></div>}
        {state.preparing_tun&&platform==="windows"&&<div role="status" className="home-banner warning-note">{t(state.preparation_cancelled?"已取消 TUN 操作，等待安装程序结束":"正在等待 TUN 安装确认")}<button className="text-link" disabled={state.preparation_cancelled} onClick={()=>void invoke("cancel_tun_preparation").catch(e=>setError(String(e)))}>{t("取消")}</button></div>}
        {state.preparing_tun&&mobile&&<div role="status" className="home-banner warning-note">{t("正在建立 VPN 连接…")}</div>}
        {pendingNodeSync&&<div role="status" className="home-banner warning-note">{state.connected?t("订阅权益已变化，断开后刷新节点"):nodeSyncFailed?t("节点同步失败，请重试"):t("正在同步订阅节点…")}{nodeSyncFailed&&!state.connected&&<button className="text-link" disabled={settingsDisabled} onClick={()=>setNodeSyncFailed(false)}>{t("重试")}</button>}</div>}
        {!state.connected&&!state.holding&&!state.message&&eligibleAccount===null&&<div role="status" className="home-banner warning-note">{t(homeAccountError?"账户权益未确认，请重试":"正在核对账户权益…")}{homeAccountError&&<button className="text-link" disabled={account.loading||busy} onClick={account.refresh}>{t("重试")}</button>}</div>}
        {(error||state.message||nodeError)&&<div role="alert" className="home-banner error-banner">{t(error||state.message||nodeError||"")}</div>}
      </div>
      {mobile&&<div className="mobile-home-heading page-heading"><h1>{t("连接")}</h1><span className="muted">{connectionStatusLabel}</span></div>}
      <div className="connection-focus">
        {mobile&&<button className="mobile-map-node node-summary secondary" onClick={()=>setPage("nodes")} aria-label={t("节点选择")}><NodeIdentity name={currentNodeName} tags={currentNode?.tags}/><DelayBadge name={currentNode?.name??""} value={currentNode?delays[currentNode.id]:undefined} pending={currentNode?pending.has(currentNode.id):false}/><Icon name="chevron"/></button>}
        <span className={"status-chip "+(verifiedExit&&!state.holding&&!state.message?"success":state.holding||state.message||failedExit?"warning":"neutral")} role="status">{connectionStatusLabel}</span>
        <div className={"connect-halo "+(state.connected?"connected":"")}><button className="connect-button" aria-label={connectLabel} disabled={(!statusKnown&&!state.connected&&!state.holding&&!state.message) || busy || securityResetting || installingUpdate || state.installing_update || state.preparing_tun || (!state.connected&&!state.holding&&!state.message&&(pendingNodeSync||eligibleAccount!==true)) || (testing&&!state.connected&&!state.holding&&!state.message) || (state.selection===null&&!state.connected&&!state.holding&&!state.message)} onClick={()=>void operation(async()=> {if(state.connected || state.holding || state.message) await invoke("disconnect");else await invoke("connect");})}><Icon name="power" size={24}/><span>{busy?connectLabel:state.connected?durationLabel(state.connected_seconds):connectLabel}</span></button></div>
        {state.connected?<dl className="connection-info" aria-label={t("连接信息")} title={exitError||undefined}>
         <div><dt>IPv4</dt><dd title={exitInfo?.ipv4_error||exitInfo?.ipv4||exitError||undefined}>{infoValue(exitInfo?.ipv4)}</dd></div>
         <div><dt>IPv6</dt><dd title={exitInfo?.ipv6_error||exitInfo?.ipv6||exitError||undefined}>{infoValue(exitInfo?.ipv6)}</dd></div>
         <div><dt>{t("IP 归属地")}</dt><dd title={exitInfo?.location_error||locationLabel(exitInfo)||exitError||undefined}>{infoValue(locationLabel(exitInfo))}</dd></div>
        </dl>:<div className="connection-info-placeholder">{t("连接后显示出口 IP 与归属地")}</div>}
        {state.connected&&!exitLoading&&(failedExit||!!exitInfo?.ipv4_error||!!exitInfo?.ipv6_error||!!exitInfo?.location_error)&&<button className="exit-retry text-link" onClick={()=>setExitRevision(v=>v+1)}>{t("刷新出口信息")}</button>}
        {pendingOrderError&&<button className="order-status-link text-link" title={pendingOrderError} onClick={()=>setPage("orders")}><Icon name="receipt" size={14}/><span>{t("订单状态未能读取")}</span><Icon name="chevron" size={14}/></button>}
      </div>
      <div className={"connection-dock "+(expanded?"expanded":"collapsed")}>{(expanded||mobile)&&<div className="dock-card card"><div className="dock-controls">{!mobile&&<div className="dock-node"><h2>{t("当前节点")}</h2>
        <button className="node-summary secondary" onClick={()=>setPage("nodes")} aria-label={t("节点选择")}><NodeIdentity name={currentNodeName} tags={currentNode?.tags}/><DelayBadge name={currentNode?.name??""} value={currentNode?delays[currentNode.id]:undefined} pending={currentNode?pending.has(currentNode.id):false}/><Icon name="chevron"/></button></div>}
        <div className="connection-mode-grid">
        {(platform==="windows"||(platform==="macos"&&(state.tun_available||state.mode==="tun")))?<Segmented label={t("连接模式")} options={[{value:"system",label:t("系统代理")},{value:"tun",label:"TUN "+t("模式"),disabled:!state.tun_available,title:!state.tun_available?t(platform==="macos"?"macOS TUN 服务未就绪":"TUN（需安装至 Program Files）"):undefined}]} value={networkMode} disabled={settingsDisabled} onChange={mode=>void operation(()=>invoke("switch_network",{mode,killSwitch}))}/>:<div className="native-mode-row"><span>{t("连接模式")}</span><strong>{mobile?"VPN":t("系统代理")}</strong></div>}
        <Segmented label={t("代理模式")} options={[{value:"rule",label:t("规则")},{value:"global",label:t("全局")},{value:"direct",label:t("直连")}]} value={state.connected?state.routing_mode??"":state.preferences.proxy_mode} disabled={settingsDisabled||(state.connected&&state.routing_mode===null)} onChange={mode=>void operation(()=>invoke("set_routing_mode",{mode}))}/>
        </div></div>
        <dl className={"dock-stats"+(state.connected?"":" offline")}>
          {state.connected?<><div><dt>{t("上行")}</dt><dd>{dataSize(state.connected?state.traffic?.upload_bps:null,true)}</dd></div>
          <div><dt>{t("下行")}</dt><dd>{dataSize(state.connected?state.traffic?.download_bps:null,true)}</dd></div>
          <div><dt>{t("本次流量")}</dt><dd title={t("本地已统计流量，不是套餐计费流量")}>{dataSize(state.connected?state.traffic?.session_bytes:null)}</dd></div></>:<div className="offline-caption">{t("连接后显示实时流量")}</div>}
          <div><dt>{t("剩余流量")}</dt><dd title={homeAccountError||undefined} className={homeAccountError?"unavailable":undefined}>{homeAccount?dataSize(Math.max(0,homeAccount.quota_bytes-homeAccount.uploaded_bytes-homeAccount.downloaded_bytes)):homeAccountError?t("读取失败"):"—"}{homeAccountError&&<button type="button" className="text-link account-retry" title={homeAccount?t("显示上次成功数据"):homeAccountError} disabled={account.loading} onClick={account.refresh}>{t("重试")}</button>}</dd></div>
        </dl></div>}
        {!mobile&&<button className="dock-handle" aria-expanded={expanded} aria-label={expanded?t("收起连接信息"):t("展开连接信息")} onClick={()=>setExpanded(v=>!v)}><span>{t(expanded?"收起连接信息":"展开连接信息")}</span><Icon name={expanded?"down":"up"} size={15}/></button>}
      </div>
    </section>
    <section hidden={page!=="nodes"}><NodePicker nodes={nodes} selected={state.selection} disabled={settingsDisabled||pendingNodeSync} testing={testing} results={delays} pending={pending} onChoose={id=>void operation(()=>invoke("select_node",{id}),t("已选择节点"))} onTest={ids=>void testNodes(ids)} onCancel={()=>{testCancelled.current=true;void invoke("cancel_node_probe").catch(e=>setError(String(e)))}} refreshDisabled={settingsDisabled} onRefresh={!state.connected&&!state.holding&&!state.message?()=>void operation(()=>refreshNodeProfile(nodeRevision)):undefined}/>{pendingNodeSync&&<div role="status" className="notice">{state.connected?t("订阅权益已变化，断开后刷新节点"):nodeSyncFailed?t("节点同步失败，请重试"):t("正在同步订阅节点…")}</div>}{nodeError&&<div role="status" className="notice">{t(nodeError)}</div>}</section>
    <AccountDashboard mobile={mobile} key={accountSessionEpoch} account={account} visible={page==="account"||accountModals.includes(page)} revision={accountRevision} onNavigate={setPage} canLogout={canLogout} features={features??undefined} onLogout={()=>void operation(async()=>{const warning=await invoke<string|null>("logout");clearSignedIn(warning);})}/>

    <CommercePanel view={page==="orders"?"orders":page==="recharge"?"recharge":"plans"} visible={(page==="commerce"&&!!features?.shop)||(page==="orders"&&(!!features?.orders||!!features?.shop||!!features?.wallet))||(page==="recharge"&&!!features?.wallet)} onBusy={setCommerceBusy} features={features??undefined} onEntitlementChanged={requestNodeSync} onAccountChanged={onAccountChanged} onClose={()=>setPage("account")} onGift={()=>setPage("gift")} onOrders={()=>setPage("orders")}/><SupportPanel visible={page==="support"&&!!features?.tickets} onBusy={setSupportBusy} onBack={()=>setPage("account")}/><BenefitsPanel view={page==="gift"?"gift":page==="withdraw"?"withdraw":page==="transfer"?"transfer":"invite"} visible={(page==="benefits"&&!!features?.invite)||(page==="gift"&&!!features?.gift_card)||((page==="withdraw"||page==="transfer")&&!!features?.wallet&&!!features?.invite)} onBusy={setBenefitsBusy} features={features??undefined} onEntitlementChanged={requestNodeSync} onAccountChanged={onAccountChanged} onClose={()=>setPage(page==="gift"&&features?.shop?"commerce":"account")}/><SecurityPanel view={page==="password"?"password":page==="telegram"?"telegram":page==="traffic"?"traffic":"preferences"} visible={page==="security"||page==="password"||(page==="telegram"&&!!features?.telegram)||(page==="traffic"&&!!features?.traffic)} networkBusy={busy||testing} onBusy={setSecurityBusy} onResetting={setSecurityResetting} onReset={applyReset} onClose={()=>setPage("account")}/><DesktopSettings onBack={()=>setPage("account")} platform={platform} visible={page==="settings"} theme={state.preferences.theme} language={state.preferences.language} silentStart={state.preferences.silent_start} trayAvailable={state.tray_available} mixedPort={state.mixed_port} networkMode={networkMode} dnsMode={state.preferences.dns_mode} killSwitch={killSwitch} connectionDisabled={settingsDisabled} onDnsChange={mode=>void operation(()=>invoke("set_dns_mode",{mode}))} onKillSwitchChange={enabled=>void operation(()=>invoke("switch_network",{mode:networkMode,killSwitch:enabled}))} networkBusy={busy||testing||securityResetting} autoUpdate={state.preferences.auto_update} updateCheck={updateCheck} updateError={updateError} checkingUpdate={checkingUpdate} installingUpdate={installingUpdate} onCheckUpdate={()=>void checkUpdate()} onInstallUpdate={version=>void installUpdate(version)} installBlocked={busy||testing||commerceBusy||supportBusy||benefitsBusy||securityBusy||securityResetting} onChanged={()=>void readStatus().catch(()=>{})}/><LoginNotice/></>}
    {(nodes===null||page!=="connection")&&(error || state.message) && <div role="alert" className="notice">{t(error || state.message || "")}</div>}
    {sessionError&&<div role="status" className="notice">{t(sessionError)}</div>}
    {nodes===null&&(state.session_invalid||platform==="macos")&&statusKnown&&(state.connected||state.holding||state.message)&&<div className="notice"><button type="button" disabled={busy||state.preparing_tun||state.installing_update} onClick={()=>void operation(()=>invoke("disconnect"))}>{t("清理连接")}</button></div>}
    {state.settings_warning&&state.settings_warning!==error&&<div role="status" className="notice">{t(state.settings_warning)}</div>}
    </div>
  </main>;
}
createRoot(document.getElementById("root")!).render(<App/>);
