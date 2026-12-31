import type {PanelFeatures} from "./auth";
import {t,currentLocale} from "./i18n";
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {Icon,Modal,PageHeader,ToolButton,ServiceRow,type IconName} from "./ui";
import type {Page} from "./nav-icons";

export type Currency = {currency:string;currency_symbol:string};
export type Account = {
  currency:Currency;
  email:string; balance_cents:number; banned:boolean; plan_name:string|null;
  plan_id:number|null; discount_percent:number|null; expired_at:number|null; uploaded_bytes:number; downloaded_bytes:number; quota_bytes:number;
  device_limit:number|null; speed_limit:number|null; next_reset_at:number|null;
};
export type Plan = {
  id:number; name:string; transfer_enable:number; device_limit:number|null; speed_limit:number|null;
  content?:string|null; renew?:boolean;
  month_price:number|null; quarter_price:number|null; half_year_price:number|null;
  year_price:number|null; two_year_price:number|null; three_year_price:number|null;
  onetime_price:number|null; reset_price:number|null;
};
export const money=(cents:number, config:Currency)=>{
  if(!Number.isSafeInteger(cents))return t("金额无效");
  const n=BigInt(Math.abs(cents));
  return (cents<0?"−":"")+(config.currency_symbol||config.currency+" ")+String(n/100n)+"."+String(n%100n).padStart(2,"0");
};
export function displayTrafficGB(gb:number){
 if(!Number.isFinite(gb)||gb<0)return "—";
 const units=["GB","TB","PB"];let n=gb,i=0;
 while(n>=1024&&i<units.length-1){n/=1024;i++}
 return new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:2}).format(n)+" "+units[i];
}
const traffic=(bytes:number)=>displayTrafficGB(bytes/1073741824);
export function planTitle(name:string){return name.replace(/\p{Extended_Pictographic}|️|‍/gu,"").replace(/\s+/g," ").trim()||t("套餐")}
function displayWallet(cents:number,config:Currency){
 if(!Number.isSafeInteger(cents))return t("金额无效");
 const n=BigInt(Math.abs(cents));return (cents<0?"−":"")+(config.currency_symbol||config.currency+" ")+new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:0}).format(n/100n)+"."+String(n%100n).padStart(2,"0");
}
export const date=(seconds:number)=>new Date(seconds*1000).toLocaleDateString(currentLocale());
export const limit=(n:number|null,unit:string)=>n===null||n===0?t("不限"):n+" "+unit;
export type AccountRefresh = {
  value:Account|null; error:string; loading:boolean; refresh:()=>void;
};
const ACCOUNT_REFRESH_MS=5*60*1000;
type Snapshot = Omit<AccountRefresh,"refresh"> & {sessionKey:number|null};
type RefreshController = {sessionKey:number;lastRevision:number;request:(invalidate:boolean)=>void};
const emptySnapshot=(sessionKey:number|null):Snapshot=>({sessionKey,value:null,error:"",loading:sessionKey!==null});

/** One account request stream per authenticated session, shared by all pages.
 * The session epoch is changed only by login/logout, not by node refresh.
 * An account mutation invalidates a pending read and requests one newer read;
 * interval ticks never overlap. No failure clears a valid same-session value.
 */
export function useAccountRefresh(sessionKey:number|null,revision=0):AccountRefresh{
  const [snapshot,setSnapshot]=useState<Snapshot>(()=>emptySnapshot(sessionKey));
  const controller=useRef<RefreshController|null>(null);
  const refresh=useCallback(()=>{
    if(sessionKey!==null&&controller.current?.sessionKey===sessionKey)controller.current.request(true);
  },[sessionKey]);
  useEffect(()=>{
    setSnapshot(emptySnapshot(sessionKey));
    if(sessionKey===null)return;
    let disposed=false,inFlight=false,invalidated=false;
    const request=(invalidate:boolean)=>{
      if(disposed)return;
      if(inFlight){
        if(invalidate)invalidated=true;
        return;
      }
      inFlight=true;invalidated=false;
      setSnapshot(old=>({...old,sessionKey,loading:true}));
      void (async()=>{
        try{
          const next=await invoke<Account>("account");
          if(!disposed&&!invalidated)setSnapshot({sessionKey,value:next,error:"",loading:false});
        }catch(e){
          if(!disposed&&!invalidated)setSnapshot(old=>({...old,sessionKey,error:String(e),loading:false}));
        }finally{
          inFlight=false;
          if(!disposed&&invalidated)request(false);
        }
      })();
    };
    const current:RefreshController={sessionKey,lastRevision:revision,request};
    controller.current=current;
    request(false);
    const timer=window.setInterval(()=>request(false),ACCOUNT_REFRESH_MS);
    return ()=>{
      disposed=true;
      window.clearInterval(timer);
      if(controller.current===current)controller.current=null;
    };
    // Revision changes invalidate rather than reset the current session stream.
  },[sessionKey]);
  useEffect(()=>{
    const current=controller.current;
    if(current&&current.sessionKey===sessionKey&&current.lastRevision!==revision){
      current.lastRevision=revision;
      current.request(true);
    }
  },[sessionKey,revision]);
  const shown=snapshot.sessionKey===sessionKey?snapshot:emptySnapshot(sessionKey);
  return {value:shown.value,error:shown.error,loading:shown.loading,refresh};
}

function useData<T>(command:string,active:boolean,externalRevision=0) {
  const [value,setValue]=useState<T|null>(null);
  const [error,setError]=useState("");
  const [loading,setLoading]=useState(false);
  const [revision,setRevision]=useState(0);
  useEffect(()=>{
    if(!active)return;
    let live=true;
    setLoading(true);
    invoke<T>(command).then(result=>{if(live){setValue(result);setError("")}}).catch(e=>{if(live)setError(String(e))}).finally(()=>{if(live)setLoading(false)});
    return ()=>{live=false};
  },[active,revision,command,externalRevision]);
  return {value,error,loading,refresh:()=>setRevision(r=>r+1)};
}
export const periods = [["month_price","月付"],["quarter_price","季付"],["half_year_price","半年付"],["year_price","年付"],["two_year_price","两年付"],["three_year_price","三年付"],["onetime_price","一次性"],["reset_price","流量重置"]] as const;

export function AccountDashboard({visible,revision,account,onNavigate,canLogout,onLogout,features,mobile=false}:{mobile?:boolean;features?:PanelFeatures;visible:boolean;revision:number;account:AccountRefresh;onNavigate:(page:Page)=>void;canLogout:boolean;onLogout:()=>void}){
 const invite=useData<{stat:[number,number,number,number,number]}>("invite_info",visible&&features?.invite!==false&&features?.wallet!==false,revision);
 const v=account.value,used=v?v.uploaded_bytes+v.downloaded_bytes:0;
 const [confirm,setConfirm]=useState(false);
 const valid=!!v?.plan_id&&!v.banned&&(v.expired_at===null||v.expired_at>Date.now()/1000);
 const active=valid&&v!.quota_bytes>used;
 const exhausted=valid&&!active;
 const navItems:readonly [Page,string,IconName][]=[["orders","订单记录","receipt"],["gift","礼品卡兑换","gift"],["support","工单支持","message"],["benefits","邀请好友","gift"],["password","修改密码","lock"],["telegram","Telegram 通知","send"]];
 return <section className="account-view" hidden={!visible}>
 <PageHeader title={t("账户")}><ToolButton disabled={account.loading||invite.loading} onClick={()=>{account.refresh();invite.refresh()}}><Icon name="refresh" size={14}/>{account.loading||invite.loading?t("刷新中…"):t("刷新")}</ToolButton></PageHeader>
 {account.error&&<div className="inline-error section-head" role="alert"><span>{t(account.error)}{account.value&&<> · {t("显示上次成功数据")}</>}</span><ToolButton disabled={account.loading} onClick={account.refresh}>{account.loading?t("刷新中…"):t("重试")}</ToolButton></div>}
 <div className="card account-identity"><span className="avatar" aria-hidden="true"><Icon name="user" size={27}/></span><strong title={v?.email}>{v?.email??(account.loading?t("加载中…"):"—")}</strong><ToolButton onClick={()=>onNavigate("security")}>{t("账户偏好")} <Icon name="chevron" size={15}/></ToolButton></div>
 <div className="account-card-grid">
 <section className="card account-summary"><div className="section-head"><h2>{t("当前套餐")}</h2><span className={"status-chip "+(active?"success":"neutral")}>{active?t("生效中"):v?.banned?t("账号已封禁"):exhausted?t("流量已用尽"):v?.plan_name?t("已到期"):v?t("未订阅"):"—"}</span></div><strong className="plan-name" title={v?t("设备限制")+": "+limit(v.device_limit,"IP")+" | "+t("速度限制")+": "+limit(v.speed_limit,"Mbps")+" | "+t("下次重置")+": "+(v.next_reset_at===null?"—":date(v.next_reset_at)):undefined}>{v?.plan_name?planTitle(v.plan_name):v?t("未订阅"):"—"}</strong>
 <div className="usage"><div className="usage-label"><span className="muted" title={v?((used/1073741824)+" / "+(v.quota_bytes/1073741824)+" GB"):undefined}>{t("已用流量")} {v?traffic(used)+" / "+traffic(v.quota_bytes):"—"}</span>{v&&v.quota_bytes>0&&<strong>{new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:1,style:"percent"}).format(used/v.quota_bytes)}</strong>}</div>{v&&v.quota_bytes>0&&<progress max={v.quota_bytes} value={Math.min(used,v.quota_bytes)} aria-label={t("已用流量")}/>}</div>
 <div className="muted">{t("到期时间")} {v?.plan_name?(v.expired_at===null?t("长期有效"):date(v.expired_at)):"—"}</div>
 <div className="button-row account-plan-actions">{features?.shop!==false&&<button onClick={()=>onNavigate("commerce")}>{t("续费")}</button>}{features?.traffic!==false&&<button className="text-link" onClick={()=>onNavigate("traffic")}>{t("流量明细")} <Icon name="chevron" size={15}/></button>}</div></section>
 {features?.wallet!==false&&<section className="card account-summary"><h2>{t("我的钱包")}</h2><div className="wallet-balance-row"><div><strong className="wallet-amount">{v?displayWallet(v.balance_cents,v.currency):"—"}</strong><div className="muted">{t("账户余额")}</div></div><button onClick={()=>onNavigate("recharge")}>{t("充值")}</button></div>
 {features?.invite!==false&&invite.error&&<div className="inline-error section-head" role="alert"><span>{t(invite.error)}{invite.value&&<> · {t("显示上次成功数据")}</>}</span><ToolButton disabled={invite.loading} onClick={invite.refresh}>{invite.loading?t("刷新中…"):t("重试")}</ToolButton></div>}
 {features?.invite!==false&&<><div className="wallet-stats muted"><span>{t("可用佣金")} {v&&invite.value?money(invite.value.stat[4],v.currency):"—"}</span><span>{t("累计返佣")} {v&&invite.value?money(invite.value.stat[1],v.currency):"—"}</span></div>
 <div className="wallet-actions"><button className="text-link" onClick={()=>onNavigate("withdraw")}>{t("提现")}<Icon name="chevron" size={14}/></button><button className="text-link" onClick={()=>onNavigate("transfer")}>{t("划转")}<Icon name="chevron" size={14}/></button></div></>}</section>}</div>
 <section className="card account-services"><h2>{t("账户服务")}</h2><div className="service-grid">{navItems.filter(([id])=>id==="orders"?features?.orders!==false||features?.wallet===true:id==="gift"?features?.gift_card===true&&features?.shop===false:id==="support"?features?.tickets!==false:id==="benefits"?features?.invite!==false:id==="telegram"?features?.telegram!==false:true).map(([id,label,icon])=><ServiceRow key={id} icon={icon} label={t(label)} onClick={()=>onNavigate(id)}/>)}{mobile&&<ServiceRow icon="sliders" label={t("设置")} onClick={()=>onNavigate("settings")}/>}</div><div className="account-exit"><ServiceRow exit icon="logout" label={t("退出登录")} disabled={!canLogout} onClick={()=>setConfirm(true)}/></div></section>
 {confirm&&visible&&<Modal title={t("退出登录")} onClose={()=>setConfirm(false)}><p>{t("确认退出登录？")}</p><div className="button-row"><button className="secondary" onClick={()=>setConfirm(false)}>{t("取消")}</button><button disabled={!canLogout} onClick={()=>{setConfirm(false);onLogout()}}>{t("退出登录")}</button></div></Modal>}
 </section>
}
