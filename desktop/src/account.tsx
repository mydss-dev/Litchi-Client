import {t,currentLocale} from "./i18n";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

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
const traffic=(bytes:number)=>new Intl.NumberFormat(currentLocale(),{maximumFractionDigits:2}).format(bytes/1073741824)+" GB";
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
export function AccountPanel({revision=0}:{revision?:number}){
  const {value,error,loading,refresh}=useData<Account>("account",true,revision);
  const used=value ? value.uploaded_bytes+value.downloaded_bytes : 0;
  return <section className="card account-panel" aria-labelledby="account-heading">
    <div className="section-head"><h2 id="account-heading">{t("我的套餐")}</h2><button className="secondary compact" disabled={loading} onClick={refresh}>{loading?t("刷新中…"):t("刷新")}</button></div>
    {error&&<p role="alert" className="inline-error">{t(error)}</p>}
    {value?<><div className="plan-name">{value.plan_name??t("未订阅套餐")}</div>
      <div className="email" title={value.email}>{value.email}</div>
      {value.banned&&<p role="alert">{t("账号已封禁")}</p>}
      <dl className="data-grid"><div><dt>{t("到期时间")}</dt><dd>{value.plan_name?(value.expired_at===null?t("长期有效"):date(value.expired_at)):t("未订阅")}</dd></div>
      <div><dt>{t("账户余额")}</dt><dd>{money(value.balance_cents,value.currency)}</dd></div></dl>
      <div className="usage"><div className="section-head"><span>{t("已用流量")}</span><strong>{traffic(used)} / {traffic(value.quota_bytes)}</strong></div>
      {value.quota_bytes>0&&<progress max={value.quota_bytes} value={Math.min(used,value.quota_bytes)} aria-label={t("已用流量")}/>}</div>
      <dl className="data-grid"><div><dt>{t("设备限制")}</dt><dd>{limit(value.device_limit,"IP")}</dd></div><div><dt>{t("速度限制")}</dt><dd>{limit(value.speed_limit,"Mbps")}</dd></div>
      <div><dt>{t("下次重置")}</dt><dd>{value.next_reset_at===null?"—":date(value.next_reset_at)}</dd></div></dl>
    </>:<div className="account-loading" role="status">{loading?t("正在读取套餐…"):error?t("未能读取套餐"):t("等待加载")}</div>}
  </section>
}
export const periods = [["month_price","月付"],["quarter_price","季付"],["half_year_price","半年付"],["year_price","年付"],["two_year_price","两年付"],["three_year_price","三年付"],["onetime_price","一次性"],["reset_price","流量重置"]] as const;
