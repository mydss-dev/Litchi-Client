import type {PanelFeatures} from "./auth";
import {showToast} from "./toast";
import {t,currentLocale} from "./i18n";
import {useCallback,useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {Icon,Modal,PageHeader,ToolButton} from "./ui";
import {date,money,type Account,type Currency} from "./account";
type Preview={code_info:{template:{name:string;description:string|null;type:number;type_name:string};expires_at:number|null;plan_info?:{id:number;name:string}|null};reward_preview:Record<string,unknown>;can_redeem:boolean;reason:string|null;conditions:string[]};
type Receipt={message:string;rewards:Record<string,unknown>;invite_rewards?:Record<string,unknown>|null;template_name:string};
type Invite={codes:{code:string;pv:number;created_at:number}[];stat:[number,number,number,number,number]};
type Config=Currency&{withdraw_methods:string[];withdraw_close:number};
type LogPage={data:{id:number;order_amount:number;get_amount:number;trade_no:string;created_at:number}[];total:number};
const cents=(text:string)=>{const m=/^(\d+)(?:\.(\d{1,2}))?$/.exec(text.trim());if(!m)return null;const v=Number(m[1])*100+Number((m[2]??"").padEnd(2,"0"));return Number.isSafeInteger(v)&&v>0?v:null;};
function Rewards({value,currency,preview,planName}:{value:Record<string,unknown>;currency?:Currency;preview:boolean;planName?:string}){
 const rows:string[]=[];
 if(typeof value.balance==="number"&&value.balance>0)rows.push(t("余额 ")+(currency?money(value.balance,currency):`${value.balance} (${t("货币最小单位")})`));
 if(typeof value.transfer_enable==="number"&&value.transfer_enable>0)rows.push(t("流量 ")+(preview?value.transfer_enable:value.transfer_enable/1073741824).toLocaleString(currentLocale(),{maximumFractionDigits:3})+" GB");
 if(typeof value.expire_days==="number"&&value.expire_days>0)rows.push(t("有效期 ")+value.expire_days+t(" 天"));
 if(typeof value.plan_validity_days==="number"&&value.plan_validity_days>0)rows.push(t("套餐有效期 ")+value.plan_validity_days+t(" 天"));
 if(typeof value.device_limit==="number"&&value.device_limit>0)rows.push(t("设备额度 +")+value.device_limit);
 if(typeof value.plan_id==="number"&&value.plan_id>0)rows.push(planName?`${t("套餐权益")} · ${planName}`:`${t("套餐权益")} #${value.plan_id}`);
 if(value.reset_traffic===true||value.reset_package===true)rows.push(t("重置当期流量"));
 return rows.length?<ul className="benefit-list">{rows.map((row,i)=><li key={i}>{row}</li>)}</ul>:<p className="muted">{t("具体权益以到账结果为准。")}</p>
}
export function BenefitsPanel({view,visible,onBusy,onAccountChanged,onEntitlementChanged,onClose,features}:{features?:PanelFeatures;onEntitlementChanged?:()=>void;view:"invite"|"gift"|"withdraw"|"transfer";visible:boolean;onBusy:(v:boolean)=>void;onAccountChanged:()=>void;onClose:()=>void}){
 const [snapshot,setData]=useState<{view:typeof view;invite:Invite|null;config:Config|null;logs:LogPage|null}|null>(null),[loading,setLoading]=useState(false),[error,setError]=useState("");
 const [code,setCode]=useState(""),[checked,setChecked]=useState<{code:string;preview:Preview}|null>(null),[receipt,setReceipt]=useState<(Receipt&{planName?:string})|null>(null);
 const [amount,setAmount]=useState(""),[confirm,setConfirm]=useState<"transfer"|"withdraw"|null>(null),[method,setMethod]=useState(""),[account,setAccount]=useState(""),[page,setPage]=useState(1);
 const [busy,setBusy]=useState(false),[link,setLink]=useState(""),[linkError,setLinkError]=useState("");
 const action=useRef(false),generation=useRef(0),linkGeneration=useRef(0);
 const data=snapshot?.view===view?snapshot:null;
 const [uncertain,setUncertain]=useState(false),[moneyFresh,setMoneyFresh]=useState(false);
 const load=useCallback(async(p:number)=>{
  const gen=++generation.current;setLoading(true);setMoneyFresh(false);setConfirm(null);
  try{
    const [invite,config,logs]=await Promise.allSettled([
      view==="gift"||features?.invite===false?Promise.resolve(null):invoke<Invite>("invite_info"),
      invoke<Config>("invite_config"),
      view==="invite"&&features?.invite!==false?invoke<LogPage>("commission_details",{page:p}):Promise.resolve(null)
    ]);
    if(gen!==generation.current)return false;
    setData(old=>({view,invite:invite.status==="fulfilled"?invite.value:old?.view===view?old.invite:null,config:config.status==="fulfilled"?config.value:old?.view===view?old.config:null,logs:logs.status==="fulfilled"?logs.value:old?.view===view?old.logs:null}));
    setMoneyFresh(invite.status==="fulfilled"&&invite.value!==null&&config.status==="fulfilled");
    if(logs.status==="fulfilled")setPage(p);
    if(config.status==="fulfilled")setMethod(m=>config.value.withdraw_methods.includes(m)?m:config.value.withdraw_methods[0]??"");
    const failures=[invite,config,logs].flatMap(x=>x.status==="rejected"?[String(x.reason)]:[]);
    if(failures.length)setError(failures.join(" · "));
    else setError("");
    return failures.length===0;
  }
  catch(e){if(gen===generation.current)setError(t("权益数据加载失败：")+String(e));return false;}
  finally{if(gen===generation.current)setLoading(false);}
 },[view,features?.invite]);
 useEffect(()=>{if(visible){setError("");void load(1)}return()=>{generation.current++;setMoneyFresh(false);setConfirm(null)}},[visible,load]);
 const firstCode=data?.invite?.codes[0]?.code;
 useEffect(()=>{if(!visible||view!=="invite"||!firstCode)return;const rev=++linkGeneration.current;setLink("");setLinkError("");invoke<string>("invite_link",{code:firstCode}).then(url=>{if(rev===linkGeneration.current)setLink(url)}).catch(e=>{if(rev===linkGeneration.current)setLinkError(String(e))});return()=>{linkGeneration.current++}},[visible,view,firstCode]);
 async function run(fn:()=>Promise<void>){if(action.current)return;action.current=true;setBusy(true);onBusy(true);setError("");try{await fn()}catch(e){setError(String(e));setConfirm(null);if(String(e).includes("未确认")){setChecked(null);setAmount("");setAccount("");if(view==="transfer"||view==="withdraw")setUncertain(true);onAccountChanged();await load(page);setError(String(e))}}finally{action.current=false;setBusy(false);onBusy(false)}}
 async function copy(value:string){try{await navigator.clipboard.writeText(value);showToast("已复制","success")}catch(e){setError(t("复制失败，请选中文本手动复制"))}}
 const v=cents(amount),available=data?.invite?.stat[4]??0;
 const body=<section className="commerce-view" hidden={!visible}>
 <PageHeader onBack={onClose} hidden={view!=="invite"} title={t("邀请好友")}><ToolButton disabled={busy||loading} onClick={()=>{setError("");void load(page)}}><Icon name="refresh" size={14}/>{loading?t("刷新中…"):t("刷新")}</ToolButton></PageHeader>
 {error&&<div className="inline-error" role="alert">{t(error)}{(view==="transfer"||view==="withdraw")&&!moneyFresh&&<ToolButton disabled={busy||loading} onClick={()=>void load(page)}>{t("重试")}</ToolButton>}</div>}
 {uncertain&&(view==="transfer"||view==="withdraw")&&<div role="alert" className="inline-error"><p>{t("上次操作结果未确认，请核对账户和记录后再操作。")}</p><ToolButton disabled={busy||loading} onClick={()=>void run(async()=>{await invoke<Account>("account");onAccountChanged();if(await load(page)){setAmount("");setAccount("");setUncertain(false)}})}>{t("已核对，重新操作")}</ToolButton></div> }
 {view==="invite"&&data?.invite&&data.config&&<div className="metric-grid four">{[[t("已邀请"),String(data.invite.stat[0])],[t("累计返佣"),money(data.invite.stat[1],data.config)],[t("待确认返佣"),money(data.invite.stat[2],data.config)],[t("可用佣金"),money(available,data.config)]].map(([label,value])=><section className="card metric-tile" key={label}><span>{label}</span><strong>{value}</strong></section>)}</div>}
 <div className={view==="invite"?"full-detail invite-detail":"single-form"}>
 <div hidden={view!=="gift"&&view!=="invite"} className="commerce-column"><section hidden={view!=="gift"} className="card commerce-column">
 <label>{t("兑换码")}<input value={code} maxLength={32} spellCheck={false} autoComplete="off" disabled={busy} onChange={e=>{setCode(e.target.value);setChecked(null);setReceipt(null)}} placeholder={t("输入兑换码")}/></label>
 <button disabled={busy||features?.gift_card===false||code.trim().length<8} onClick={()=>void run(async()=>{setReceipt(null);setChecked(null);const raw=code.trim();const preview=await invoke<Preview>("gift_check",{raw});setChecked({code:raw,preview})})}>{t("查询礼品卡")}</button>
 {checked&&view==="gift"&&<div className="catalog-item"><h3>{checked.preview.code_info.template.name}</h3><p>{checked.preview.code_info.template.type_name}</p>{checked.preview.code_info.template.description&&<p>{checked.preview.code_info.template.description}</p>}{checked.preview.code_info.expires_at&&<p>{t("有效至 ")}{date(checked.preview.code_info.expires_at)}</p>}
 {checked.preview.code_info.template.type===3?<p>{t("盲盒奖励以实际兑换结果为准。")}</p>:<Rewards value={checked.preview.reward_preview} currency={data?.config??undefined} planName={checked.preview.code_info.plan_info?.name} preview/>}
 {checked.preview.conditions.map((c,i)=><p key={i}>{c}</p>)}
 {!checked.preview.can_redeem&&<p role="alert">{checked.preview.reason??t("当前不符合兑换条件")}</p>}
 <button disabled={busy||features?.gift_card===false||!checked.preview.can_redeem} onClick={()=>void run(async()=>{const result=await invoke<Receipt>("gift_redeem",{raw:checked.code});setChecked(null);setCode("");setReceipt({...result,planName:checked.preview.code_info.plan_info?.name});showToast("兑换成功","success");onAccountChanged();if(["transfer_enable","expire_days","plan_validity_days","device_limit","plan_id","reset_traffic","reset_package"].some(k=>result.rewards[k]===true||typeof result.rewards[k]==="number"&&Number(result.rewards[k])>0))onEntitlementChanged?.();await load(page)})}>{t("确认兑换")}</button></div>}
 {receipt&&view==="gift"&&<div className="catalog-item"><h3>{receipt.template_name}</h3><p>{receipt.message}</p><Rewards value={receipt.rewards} currency={data?.config??undefined} planName={receipt.planName} preview={false}/>{receipt.invite_rewards&&<><h4>{t("邀请人奖励")}</h4><Rewards value={receipt.invite_rewards} currency={data?.config??undefined} preview={false}/></>}</div>}
 </section>
 <section hidden={view!=="invite"} className="card commerce-column"><div className="section-head"><h2>{t("邀请码")}</h2><button className="compact" disabled={busy||!data?.invite} onClick={()=>void run(async()=>{await invoke("invite_create");showToast("邀请码已生成","success");await load(page)})}>{t("生成邀请码")}</button></div>{data?.invite&&<small>{t("返佣比例")} {data.invite.stat[3]}%</small>}{data?.invite?.codes.map(c=><div key={c.code} className="catalog-item"><div className="section-head"><strong>{c.code}</strong><button className="secondary compact" onClick={()=>void copy(c.code)}>{t("复制")}</button></div><p>{t("访问 ")}{c.pv}{t(" 次 · ")}{date(c.created_at)}</p><ToolButton disabled={busy} onClick={()=>void run(async()=>{const url=await invoke<string>("invite_link",{code:c.code});await copy(url)})}>{t("复制邀请链接")}</ToolButton></div>)}
 {link&&firstCode&&<div className="invite-link-row"><input aria-label={t("邀请链接")} value={link} readOnly onFocus={e=>e.target.select()}/><button className="compact" onClick={()=>void copy(link)}>{t("复制链接")}</button></div>}{linkError&&firstCode&&<p className="inline-error" role="alert">{t(linkError)}</p>}
 {data?.invite&&data.invite.codes.length===0&&<p className="muted">{t("暂无邀请码")}</p>}

 </section></div>
 <div hidden={view==="gift"} className="commerce-column"><section hidden={view==="invite"} className="card commerce-column">{data?.invite&&data.config?<><div className="wallet-modal-summary"><span className="muted">{t("可用佣金")}</span><strong>{money(available,data.config)}</strong></div>
 <div className="commerce-column" hidden={view!=="transfer"}><label>{t("划转金额（")}{data.config.currency}）<div className="coupon-row"><input inputMode="decimal" value={amount} disabled={busy||confirm!==null} onChange={e=>setAmount(e.target.value)} placeholder={t("输入金额")}/><button className="secondary" type="button" disabled={busy||loading||!moneyFresh||confirm!==null||available<=0} onClick={()=>setAmount(String(Math.floor(available/100))+"."+String(available%100).padStart(2,"0"))}>{t("全部")}</button></div></label>
 {confirm==="transfer"?<><p>{t("将 ")}{v!==null?money(v,data.config):""}{t(" 佣金转入账户余额？")}</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>{t("取消")}</button><button disabled={busy||loading||!moneyFresh||uncertain||v===null||v>available} onClick={()=>void run(async()=>{if(v===null)return;await invoke("transfer_commission",{amount:v});setConfirm(null);setAmount("");showToast("划转成功","success");onAccountChanged();await load(page)})}>{t("确认划转")}</button></div></>:<button disabled={busy||uncertain||loading||!moneyFresh||v===null||v>available||confirm!==null} onClick={()=>setConfirm("transfer")}>{t("划转到余额")}</button>}</div>
 <div className="commerce-column" hidden={view!=="withdraw"}>{data.config.withdraw_close===0&&data.config.withdraw_methods.length>0&&<><label>{t("提现方式")}<select value={method} disabled={busy||confirm!==null} onChange={e=>setMethod(e.target.value)}>{data.config.withdraw_methods.map(m=><option key={m} value={m}>{m}</option>)}</select></label><label>{t("提现账户")}<input value={account} disabled={busy||confirm!==null} onChange={e=>setAccount(e.target.value)} placeholder={t("输入收款账户")}/></label>
 {confirm==="withdraw"?<><p>{t("确认提交提现工单？提交不代表已付款。")}</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>{t("取消")}</button><button disabled={busy||loading||!moneyFresh||uncertain||!method||!account.trim()||available<=0} onClick={()=>void run(async()=>{await invoke("request_withdrawal",{method,account});setConfirm(null);setAccount("");showToast("提现工单已提交，请在工单查看","success");await load(page)})}>{t("确认申请")}</button></div></>:<button className="secondary" disabled={busy||uncertain||loading||!moneyFresh||!method||!account.trim()||available<=0||confirm!==null} onClick={()=>setConfirm("withdraw")}>{t("申请提现")}</button>}</>}{data.config.withdraw_close!==0||data.config.withdraw_methods.length===0?<p className="muted">{t("当前未开放提现")}</p>:null}</div>
 </>:<p role="status">{loading?t("读取返佣数据…"):t("未能读取返佣数据")}</p>}</section>
 <section hidden={view!=="invite"} className="card commerce-column"><h2>{t("返佣明细")}</h2>{data?.logs&&data.config&&<>{data.logs.data.length===0?<p className="muted">{t("暂无返佣记录")}</p>:<div className="traffic-table"><table><thead><tr><th>{t("日期")}</th><th>{t("订单号")}</th><th>{t("订单金额")}</th><th>{t("佣金")}</th></tr></thead><tbody>{data.logs.data.map(l=><tr key={l.id}><td>{date(l.created_at)}</td><td title={l.trade_no}>{l.trade_no}</td><td>{money(l.order_amount,data.config!)}</td><td>{money(l.get_amount,data.config!)}</td></tr>)}</tbody></table></div>}
 <div className="button-row" hidden={data.logs.total<=10}><button className="secondary" disabled={busy||loading||page<=1} onClick={()=>void load(page-1)}>{t("上一页")}</button><button className="secondary" disabled={busy||loading||page*10>=data.logs.total} onClick={()=>void load(page+1)}>{t("下一页")}</button></div></>}</section></div>
 </div></section>;
 return visible&&view!=="invite"?<Modal variant={view==="gift"?"gift":view==="withdraw"?"withdraw":"transfer"} title={t(view==="gift"?"礼品卡兑换":view==="withdraw"?"申请提现":"划转到余额")} busy={busy} onClose={()=>{setConfirm(null);onClose()}}>{body}</Modal>:body;
}
