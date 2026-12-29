import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Currency = {currency:string;currency_symbol:string};
type Account = {
  currency:Currency;
  email:string; balance_cents:number; banned:boolean; plan_name:string|null;
  expired_at:number|null; uploaded_bytes:number; downloaded_bytes:number; quota_bytes:number;
  device_limit:number|null; speed_limit:number|null; next_reset_at:number|null;
};
type Plan = {
  id:number; name:string; transfer_enable:number; device_limit:number|null; speed_limit:number|null;
  month_price:number|null; quarter_price:number|null; half_year_price:number|null;
  year_price:number|null; two_year_price:number|null; three_year_price:number|null;
  onetime_price:number|null; reset_price:number|null;
};
const money=(cents:number, config:Currency)=> (config.currency_symbol || config.currency+" ") + (cents/100).toFixed(2);
const traffic=(bytes:number)=>new Intl.NumberFormat("zh-CN",{maximumFractionDigits:2}).format(bytes/1073741824)+" GB";
const date=(seconds:number)=>new Date(seconds*1000).toLocaleDateString("zh-CN");
const limit=(n:number|null,unit:string)=>n===null||n===0?"不限":n+" "+unit;
function useData<T>(command:string,active:boolean) {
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
  },[active,revision,command]);
  return {value,error,loading,refresh:()=>setRevision(r=>r+1)};
}
export function AccountPanel(){
  const {value,error,loading,refresh}=useData<Account>("account",true);
  const used=value ? value.uploaded_bytes+value.downloaded_bytes : 0;
  return <section className="card account-panel" aria-labelledby="account-heading">
    <div className="section-head"><h2 id="account-heading">我的套餐</h2><button className="secondary compact" disabled={loading} onClick={refresh}>{loading?"刷新中…":"刷新"}</button></div>
    {error&&<p role="alert" className="inline-error">{error}</p>}
    {value?<><div className="plan-name">{value.plan_name??"未订阅套餐"}</div>
      <div className="email" title={value.email}>{value.email}</div>
      {value.banned&&<p role="alert">账号已封禁</p>}
      <dl className="data-grid"><div><dt>到期时间</dt><dd>{value.plan_name?(value.expired_at===null?"长期有效":date(value.expired_at)):"未订阅"}</dd></div>
      <div><dt>账户余额</dt><dd>{money(value.balance_cents,value.currency)}</dd></div></dl>
      <div className="usage"><div className="section-head"><span>已用流量</span><strong>{traffic(used)} / {traffic(value.quota_bytes)}</strong></div>
      {value.quota_bytes>0&&<progress max={value.quota_bytes} value={Math.min(used,value.quota_bytes)} aria-label="已用流量"/>}</div>
      <dl className="data-grid"><div><dt>设备限制</dt><dd>{limit(value.device_limit,"IP")}</dd></div><div><dt>速度限制</dt><dd>{limit(value.speed_limit,"Mbps")}</dd></div>
      <div><dt>下次重置</dt><dd>{value.next_reset_at===null?"—":date(value.next_reset_at)}</dd></div></dl>
    </>:<div className="account-loading" role="status">{loading?"正在读取套餐…":error?"未能读取套餐":"等待加载"}</div>}
  </section>
}
const periods = [["month_price","月付"],["quarter_price","季付"],["half_year_price","半年付"],["year_price","年付"],["two_year_price","两年付"],["three_year_price","三年付"],["onetime_price","一次性"],["reset_price","流量重置"]] as const;
export function CatalogPanel(){
  const [expanded,setExpanded]=useState(false);
  const {value,error,loading,refresh}=useData<{currency:Currency;plans:Plan[]}>("catalog",expanded);
  return <section className="card catalog-panel"><div className="section-head"><h2>套餐列表</h2><button className="secondary compact" aria-expanded={expanded} onClick={()=>setExpanded(v=>!v)}>{expanded?"收起":"查看"}</button></div>
  {expanded&&<>{error&&<p role="alert" className="inline-error">{error}</p>}{loading&&!value&&<p role="status">正在读取套餐…</p>}
    {error&&<button className="secondary" disabled={loading} onClick={refresh}>重试</button>}
    {value?.plans.length===0&&<p>暂无可购买套餐</p>}
    <div className="catalog-grid">{value?.plans.map(plan=><article key={plan.id} className="catalog-item"><h3>{plan.name}</h3><p>{plan.transfer_enable} GB · {limit(plan.device_limit,"IP")}</p><dl>{periods.filter(([key])=>plan[key]!==null).map(([key,label])=><div key={key}><dt>{label}</dt><dd>{money(plan[key]!,value.currency)}</dd></div>)}</dl></article>)}</div>
  </>}
  </section>
}
