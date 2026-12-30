import {t,currentLocale} from "./i18n";
import { useEffect, useState } from "react";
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
function useData<T>(command:string,active:boolean,externalRevision=0) {
  const [value,setValue]=useState<T|null>(null);
  const [error,setError]=useState("");
  const [loading,setLoading]=useState(false);
  const [revision,setRevision]=useState(0);
  useEffect(()=>{
    if(!active)return;
    let live=true;
    setLoading(true);setError("");
    invoke<T>(command).then(result=>{if(live)setValue(result)}).catch(e=>{if(live)setError(String(e))}).finally(()=>{if(live)setLoading(false)});
    return ()=>{live=false};
  },[active,revision,command,externalRevision]);
  return {value,error,loading,refresh:()=>setRevision(r=>r+1)};
}
export const periods = [["month_price","月付"],["quarter_price","季付"],["half_year_price","半年付"],["year_price","年付"],["two_year_price","两年付"],["three_year_price","三年付"],["onetime_price","一次性"],["reset_price","流量重置"]] as const;

export function AccountDashboard({visible,revision,onNavigate,canLogout,onLogout}:{visible:boolean;revision:number;onNavigate:(page:Page)=>void;canLogout:boolean;onLogout:()=>void}){
 const account=useData<Account>("account",visible,revision),invite=useData<{stat:[number,number,number,number,number]}>("invite_info",visible,revision);
 const v=account.value,used=v?v.uploaded_bytes+v.downloaded_bytes:0;
 const [confirm,setConfirm]=useState(false);
 const active=!!v?.plan_name&&!v.banned&&(v.expired_at===null||v.expired_at>Date.now()/1000);
 const navItems:readonly [Page,string,IconName][]=[["orders","订单记录","receipt"],["support","工单支持","message"],["benefits","邀请好友","gift"],["password","修改密码","lock"],["telegram","Telegram 通知","send"]];
 return <section className="account-view" hidden={!visible}>
 <PageHeader title={t("账户")}><ToolButton disabled={account.loading||invite.loading} onClick={()=>{account.refresh();invite.refresh()}}><Icon name="refresh" size={14}/>{t("刷新")}</ToolButton></PageHeader>
 {account.error&&<p className="inline-error" role="alert">{t(account.error)}</p>}
 <div className="card account-identity"><span className="avatar">{v?.email.charAt(0).toUpperCase()||"L"}</span><strong title={v?.email}>{v?.email??(account.loading?t("加载中…"):"—")}</strong><ToolButton onClick={()=>onNavigate("security")}>{t("账户偏好")} <Icon name="chevron" size={15}/></ToolButton></div>
 <div className="account-card-grid">
 <section className="card account-summary"><div className="section-head"><h2>{t("当前套餐")}</h2><span className={"status-chip "+(active?"success":"neutral")}>{active?t("生效中"):v?.banned?t("账号已封禁"):v?.plan_name?t("已到期"):v?t("未订阅"):"—"}</span></div><strong className="plan-name" title={v?t("设备限制")+": "+limit(v.device_limit,"IP")+" | "+t("速度限制")+": "+limit(v.speed_limit,"Mbps")+" | "+t("下次重置")+": "+(v.next_reset_at===null?"—":date(v.next_reset_at)):undefined}>{v?.plan_name?planTitle(v.plan_name):v?t("未订阅"):"—"}</strong>
 <div className="usage"><div className="usage-label"><span className="muted" title={v?((used/1073741824)+" / "+(v.quota_bytes/1073741824)+" GB"):undefined}>{t("已用流量")} {v?traffic(used)+" / "+traffic(v.quota_bytes):"—"}</span>{v&&v.quota_bytes>0&&<strong>{new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:1,style:"percent"}).format(used/v.quota_bytes)}</strong>}</div>{v&&v.quota_bytes>0&&<progress max={v.quota_bytes} value={Math.min(used,v.quota_bytes)} aria-label={t("已用流量")}/>}</div>
 <div className="muted">{t("到期时间")} {v?.plan_name?(v.expired_at===null?t("长期有效"):date(v.expired_at)):"—"}</div>
 <div className="button-row"><button onClick={()=>onNavigate("commerce")}>{t("续费")}</button><button className="secondary" onClick={()=>onNavigate("traffic")}>{t("流量明细")} <Icon name="chevron" size={15}/></button></div></section>
 <section className="card account-summary"><h2>{t("我的钱包")}</h2><div className="wallet-balance-row"><div><strong className="wallet-amount">{v?displayWallet(v.balance_cents,v.currency):"—"}</strong><div className="muted">{t("账户余额")}</div></div><button onClick={()=>onNavigate("recharge")}>{t("充值")}</button></div>
 {invite.error&&<p className="inline-error" role="alert">{t(invite.error)}</p>}
 <div className="wallet-stats muted"><span>{t("可用佣金")} {v&&invite.value?money(invite.value.stat[4],v.currency):"—"}</span><span>{t("累计返佣")} {v&&invite.value?money(invite.value.stat[1],v.currency):"—"}</span></div>
 <div className="wallet-actions"><button className="secondary" onClick={()=>onNavigate("withdraw")}>{t("提现")}</button><button className="secondary" onClick={()=>onNavigate("transfer")}>{t("划转")}</button></div></section></div>
 <section className="card account-services"><h2>{t("账户服务")}</h2><div className="service-grid">{navItems.map(([id,label,icon])=><ServiceRow key={id} icon={icon} label={t(label)} onClick={()=>onNavigate(id)}/>)}<ServiceRow exit icon="logout" label={t("退出登录")} disabled={!canLogout} onClick={()=>setConfirm(true)}/></div></section>
 {confirm&&visible&&<Modal title={t("退出登录")} onClose={()=>setConfirm(false)}><p>{t("确认退出登录？")}</p><div className="button-row"><button className="secondary" onClick={()=>setConfirm(false)}>{t("取消")}</button><button disabled={!canLogout} onClick={()=>{setConfirm(false);onLogout()}}>{t("退出登录")}</button></div></Modal>}
 </section>
}
