import {showToast} from "./toast";
import {t,currentLocale} from "./i18n";
import {useCallback,useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {Icon,Modal,PageHeader,ToolButton,Segmented} from "./ui";
import {planTitle,type Account} from "./account";

type Reminders={remind_expire:boolean;remind_traffic:boolean};
type Session={id:string;is_current:boolean;device:string;ip:string;last_used_at:number|null;expires_at:number|null;created_at:number};
type Telegram={bound:boolean;bot_username:string|null;bot_error:string|null};
type Traffic={u:number;d:number;record_at:number;server_rate:number};
type Node={id:number;name:string;protocol:string;tags?:string[]|null};
export type ResetResult={confirmed:boolean;nodes:Node[];reset_error:string|null;node_error:string|null};
const datetime=(v:number|null)=>v===null?"—":new Date(v*1000).toLocaleString(currentLocale(),{hour12:false});
const trafficDate=(v:number)=>new Date(v*1000).toLocaleDateString(currentLocale(),{timeZone:"Asia/Shanghai"});
function bytes(n:number){
 if(!Number.isFinite(n)||n<0)return t("无效");
 const units=["B","KB","MB","GB","TB","PB"];
 let i=0;while(n>=1024&&i<units.length-1){n/=1024;i++}
 return n.toLocaleString(currentLocale(),{maximumFractionDigits:2})+" "+units[i];
}
export function SecurityPanel({view,visible,networkBusy,onBusy,onResetting,onReset,onClose}:{view:"preferences"|"password"|"telegram"|"traffic";visible:boolean;networkBusy:boolean;onBusy:(v:boolean)=>void;onResetting:(v:boolean)=>void;onReset:(r:ResetResult)=>void;onClose:()=>void}){
 const [reminders,setReminders]=useState<Reminders|null>(null),[sessions,setSessions]=useState<Session[]|null>(null),[traffic,setTraffic]=useState<Traffic[]|null>(null);
 const [account,setAccount]=useState<Account|null>(null),[trafficRange,setTrafficRange]=useState<"7"|"15"|"30">("7");
 const [telegram,setTelegram]=useState<Telegram|null>(null);
 const [readErrors,setReadErrors]=useState<Record<string,string>>({}),[loading,setLoading]=useState(false),[error,setError]=useState("");
 const [old,setOld]=useState(""),[password,setPassword]=useState(""),[repeat,setRepeat]=useState(""),[busy,setBusy]=useState(false),[confirm,setConfirm]=useState<"reset"|string|null>(null);
 const active=useRef(false),generation=useRef(0);
 const [resetUncertain,setResetUncertain]=useState(false);
 const load=useCallback(async()=>{
   const g=++generation.current;setLoading(true);setReadErrors({});
   const read=<T,>(name:string,command:string,update:(value:T|null)=>void)=>invoke<T>(command)
     .then(v=>{if(g===generation.current)update(v)})
     .catch(e=>{if(g===generation.current){update(null);setReadErrors(prev=>({...prev,[name]:String(e)}))}});
   const calls:Promise<void>[]=[];
   if(view==="preferences")calls.push(read<Reminders>("reminders","account_reminders",setReminders),read<Session[]>("sessions","account_sessions",setSessions));
   if(view==="telegram")calls.push(read<Telegram>("telegram","telegram_status",setTelegram));
   if(view==="traffic")calls.push(read<Account>("account","account",setAccount),read<Traffic[]>("traffic","traffic_records",setTraffic));
   await Promise.all(calls);if(g===generation.current)setLoading(false);
 },[view]);
 useEffect(()=>{if(visible){setError("");void load()}else{setOld("");setPassword("");setRepeat("");setConfirm(null)}return()=>{generation.current++}},[visible,load]);
 async function run(fn:()=>Promise<void>){
   if(active.current)return;active.current=true;setBusy(true);onBusy(true);setError("");
   try{await fn()}catch(e){setError(String(e))}finally{active.current=false;setBusy(false);onBusy(false)}
 }
 const fieldError=(name:string)=>readErrors[name]&&<div role="alert" className="inline-error">{t(readErrors[name])} <button type="button" className="text-link" disabled={busy||loading} onClick={()=>void load()}>{t("重试")}</button></div>;
 const valid=old.length>0&&[...password].length>=8&&new TextEncoder().encode(password).length<=128&&password===repeat;
 const trafficTotal=traffic?.reduce((s,r)=>s+r.u+r.d,0);
 const daily=new Map<string,{timestamp:number;total:number}>();
 for(const row of traffic??[]){const day=trafficDate(row.record_at),previous=daily.get(day);daily.set(day,{timestamp:row.record_at,total:(previous?.total??0)+row.u+row.d});}
 const days=[...daily.entries()].sort((a,b)=>a[1].timestamp-b[1].timestamp);
 const rangeDays=days.filter(([,v])=>v.timestamp>=Date.now()/1000-Number(trafficRange)*86400);
 const today=trafficDate(Date.now()/1000);
 const todayUsed=daily.get(today)?.total;
 const maxTraffic=Math.max(1,...rangeDays.map(([,v])=>v.total));
 const quotaUsed=account?account.uploaded_bytes+account.downloaded_bytes:0;
 const body=<section hidden={!visible} className="commerce-view">
 <PageHeader onBack={onClose} hidden={view==="preferences"||view==="password"} title={t(view==="telegram"?"Telegram 通知":"流量明细")}><ToolButton disabled={busy||loading} onClick={()=>void load()}><Icon name="refresh" size={14}/>{loading?t("刷新中…"):t("刷新")}</ToolButton></PageHeader>
 {error&&<p role="alert" className="inline-error">{t(error)}</p>}
 <div className={view==="traffic"||view==="telegram"?"full-detail":"single-form"}>
 <div hidden={view==="traffic"} className="commerce-column">
 <section hidden={view!=="preferences"} className="card commerce-column"><h2>{t("邮件提醒")}</h2>{fieldError("reminders")}
 {reminders?<>{(["remind_expire","remind_traffic"] as const).map(field=><label className="toggle-row" key={field}><span>{field==="remind_expire"?t("套餐到期提醒"):t("流量使用提醒")}</span><input role="switch" type="checkbox" checked={reminders[field]} disabled={busy||loading||!!readErrors.reminders} onChange={e=>{const enabled=e.target.checked;void run(async()=>{await invoke("update_reminder",{field,enabled});showToast("提醒已更新","success");await load()})}}/></label>)}</>:<p role="status">{loading?t("读取提醒设置…"):t("未能读取提醒设置")}</p>}</section>
 <section hidden={view!=="telegram"} className="card commerce-column telegram-card">{fieldError("telegram")}
 {telegram?<><div className="section-head"><strong>{telegram.bot_username?"@"+telegram.bot_username:t("Telegram Bot")}</strong><span className={"status-chip "+(telegram.bound?"success":"warning")}>{telegram.bound?t("已绑定"):t("未绑定")}</span></div>
 {telegram.bot_error&&<p role="alert" className="inline-error">{t(telegram.bot_error)}</p>}
 {!telegram.bound&&<><div className="form-field"><span>{t("绑定命令")}</span><div className="masked-command" aria-label={t("绑定命令")}>/bind <span aria-hidden="true">••••••••••••••••••••</span></div></div><p className="muted">{t("只在官方机器人私聊中发送绑定命令。订阅链接不会显示在页面。")}</p>
 <div className="button-row"><button disabled={busy||loading||!telegram.bot_username} onClick={()=>void run(async()=>{await invoke("copy_telegram_bind");showToast("绑定命令已复制，请在机器人私聊中粘贴发送","success")})}>{t("复制绑定命令")}</button><button className="secondary" disabled={busy||loading||!telegram.bot_username} onClick={()=>void run(async()=>{await invoke("open_telegram")})}>{t("打开 Telegram")}</button></div></>}
 <button className="secondary compact" disabled={busy||loading} onClick={()=>void load()}>{t("刷新绑定状态")}</button></>:<p role="status">{loading?t("读取绑定状态…"):t("未能读取绑定状态")}</p>}</section>
 <section hidden={view!=="password"} className="card commerce-column">
 <label>{t("当前密码")}<input type="password" value={old} disabled={busy} onChange={e=>setOld(e.target.value)} autoComplete="current-password"/></label>
 <label>{t("新密码")}<input type="password" value={password} disabled={busy} onChange={e=>setPassword(e.target.value)} autoComplete="new-password" placeholder={t("至少8个字符")}/></label>
 <label>{t("确认新密码")}<input type="password" value={repeat} disabled={busy} onChange={e=>setRepeat(e.target.value)} autoComplete="new-password"/></label>
 {repeat&&repeat!==password&&<p role="alert">{t("两次密码不一致")}</p>}
 <p className="muted">{t("修改后其他登录会话将失效，当前会话保留。")}</p>
 <button disabled={busy||!valid} onClick={()=>void run(async()=>{try{await invoke("change_password",{old,newPassword:password});showToast("密码已修改，其他会话已撤销","success");await load()}finally{setOld("");setPassword("");setRepeat("")}})}>{t("修改密码")}</button></section>
 <section hidden={view!=="preferences"} className="card commerce-column"><h2>{t("订阅安全")}</h2>
 {resetUncertain&&<div className="inline-error" role="alert"><span>{t("上次重置未确认，请核对订阅后再操作。")}</span><ToolButton disabled={busy||networkBusy} onClick={()=>void run(async()=>{onResetting(true);try{const fresh=await invoke<{nodes:Node[];node_error:string|null}>("refresh_nodes");if(fresh.node_error)throw new Error(fresh.node_error);onReset({confirmed:false,nodes:fresh.nodes,reset_error:null,node_error:null});setResetUncertain(false)}finally{onResetting(false)}})}>{t("已核对，重新操作")}</ToolButton></div>}
 {confirm==="reset"?<><p>{t("重置会断开本机连接、重新生成订阅凭据。旧订阅链接将失效；旧节点凭据在节点同步后失效，其他设备需要重新获取订阅。")}</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>{t("取消")}</button><button disabled={busy||networkBusy||resetUncertain} onClick={()=>void run(async()=>{setConfirm(null);onResetting(true);try{const result=await invoke<ResetResult>("reset_subscription");onReset(result);if(result.confirmed){if(result.node_error)setError(t("订阅已重置")+t("；节点刷新失败，请到连接页重新刷新"));else showToast(t("订阅已重置")+t("，节点已刷新"),"success")}else {setResetUncertain(true);setError(t("重置未确认：")+(result.reset_error??t("未知错误"))+t("，已尝试重新获取节点，请勿重复提交。"))}}finally{onResetting(false)}})}>{t("确认重置")}</button></div></>:<button className="secondary" disabled={busy||networkBusy||resetUncertain} onClick={()=>setConfirm("reset")}>{t("重置订阅")}</button>}
 </section></div>
 <div hidden={view!=="preferences"&&view!=="traffic"} className="commerce-column">
 <details hidden={view!=="preferences"} className="card session-details"><summary>{t("登录会话")} {sessions&&<small>{sessions.length}</small>}</summary>{fieldError("sessions")}
 {sessions?.map(s=><div key={s.id} className="catalog-item"><div className="section-head"><strong>{s.device}</strong>{s.is_current&&<span className="muted">{t("当前会话")}</span>}</div><p>{s.ip}</p><p>{t("登录 ")}{datetime(s.created_at)}</p><p>{t("最后活动 ")}{datetime(s.last_used_at)}</p>
 {!s.is_current&&(confirm===s.id?<div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>{t("取消")}</button><button disabled={busy||!!readErrors.sessions} onClick={()=>void run(async()=>{setConfirm(null);await invoke("revoke_other_session",{id:s.id});showToast("会话已撤销","success");await load()})}>{t("确认撤销")}</button></div>:<button className="secondary" disabled={busy||loading||!!readErrors.sessions} onClick={()=>setConfirm(s.id)}>{t("撤销会话")}</button>)}</div>)}
 {!sessions&&<p role="status">{loading?t("读取登录会话…"):t("未能读取登录会话")}</p>}</details>
 <div hidden={view!=="traffic"} className="traffic-overview">
 {fieldError("account")}{fieldError("traffic")}
 {account&&<><section className="card commerce-column traffic-quota"><h2>{account.plan_name?planTitle(account.plan_name):t("未订阅")}</h2><div className="quota-value"><strong className="metric-value">{bytes(Math.max(0,account.quota_bytes-quotaUsed))}</strong><span className="muted">{t("剩余流量")}</span></div>{account.quota_bytes>0&&<div className="usage"><progress max={account.quota_bytes} value={Math.min(quotaUsed,account.quota_bytes)} aria-label={t("已用流量")}/><div className="usage-label muted"><span>{bytes(quotaUsed)} / {bytes(account.quota_bytes)}</span><span>{new Intl.NumberFormat(currentLocale(),{style:"percent",maximumFractionDigits:1}).format(quotaUsed/account.quota_bytes)}</span></div></div>}</section><div className="metric-grid three"><section className="card metric-tile"><span>{t("今日用量")}</span><strong>{todayUsed===undefined?"—":bytes(todayUsed)}</strong></section><section className="card metric-tile"><span>{t("本月计费流量")}</span><strong>{trafficTotal===undefined?"—":bytes(trafficTotal)}</strong></section><section className="card metric-tile"><span>{t("设备限制")}</span><strong>{account.device_limit?account.device_limit+" IP":t("不限")}</strong></section></div></>}
 {traffic&&<section className="card commerce-column"><div className="section-head"><h2>{t("流量趋势")}</h2><Segmented label={t("流量趋势")} options={[{value:"7",label:t("7天")},{value:"15",label:t("15天")},{value:"30",label:t("30天")}]} value={trafficRange} onChange={setTrafficRange}/></div><p className="muted">{t("计费流量")} {bytes(rangeDays.reduce((s,[,v])=>s+v.total,0))}{traffic.length===500?t("（达到后端500条上限）"):""}</p>{rangeDays.length?<div className="traffic-chart" role="list">{rangeDays.map(([day,v])=><div role="listitem" className="traffic-day" key={day} title={day+" · "+bytes(v.total)}><div className="traffic-bar-track"><div className="traffic-bar" style={{height:(v.total/maxTraffic*100)+"%"}}/></div><small>{new Date(v.timestamp*1000).toLocaleDateString(currentLocale(),{timeZone:"Asia/Shanghai",month:"numeric",day:"numeric"})}</small></div>)}</div>:<p className="empty-state muted">{t("暂无记录")}</p>}</section>}
 <section className="card commerce-column"><h2>{t("本月流量记录")}</h2>
 {traffic&&<><p className="muted">{t("已返回 ")}{traffic.length}{t(" 条 · 计费流量 ")}{bytes(trafficTotal??0)}{traffic.length===500?t("（达到后端500条上限）"):""}</p>
 {traffic.length===0?<p className="muted">{t("本月暂无记录")}</p>:<div className="traffic-table"><table><thead><tr><th>{t("日期")}</th><th>{t("计费上传")}</th><th>{t("计费下载")}</th><th>{t("倍率")}</th></tr></thead><tbody>{traffic.map((row,i)=><tr key={i}><td>{trafficDate(row.record_at)}</td><td>{bytes(row.u)}</td><td>{bytes(row.d)}</td><td>{row.server_rate}×</td></tr>)}</tbody></table></div>}</>}
 {!traffic&&<p role="status">{loading?t("读取流量记录…"):t("未能读取流量记录")}</p>}</section></div></div>
 </div></section>;
 return visible&&(view==="password"||view==="preferences")?<Modal variant={view==="password"?"password":"preferences"} title={t(view==="password"?"修改密码":"账户偏好")} busy={busy} onClose={()=>{setConfirm(null);setOld("");setPassword("");setRepeat("");onClose()}}>{body}</Modal>:body;
}
