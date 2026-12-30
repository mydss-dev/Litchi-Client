import {t,currentLocale} from "./i18n";
import {useCallback,useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {Icon,Modal,PageHeader,ToolButton} from "./ui";
import {date,money,type Currency} from "./account";
type Preview={code_info:{template:{name:string;description:string|null;type:number;type_name:string};expires_at:number|null};reward_preview:Record<string,unknown>;can_redeem:boolean;reason:string|null;conditions:string[]};
type Receipt={message:string;rewards:Record<string,unknown>;template_name:string};
type Invite={codes:{code:string;pv:number;created_at:number}[];stat:[number,number,number,number,number]};
type Config=Currency&{withdraw_methods:string[];withdraw_close:number};
type LogPage={data:{id:number;order_amount:number;get_amount:number;trade_no:string;created_at:number}[];total:number};
const cents=(text:string)=>{const m=/^(\d+)(?:\.(\d{1,2}))?$/.exec(text.trim());if(!m)return null;const v=Number(m[1])*100+Number((m[2]??"").padEnd(2,"0"));return Number.isSafeInteger(v)&&v>0?v:null;};
function Rewards({value,currency,preview}:{value:Record<string,unknown>;currency:Currency;preview:boolean}){
 const rows:string[]=[];
 if(typeof value.balance==="number"&&value.balance>0)rows.push(t("余额 ")+money(value.balance,currency));
 if(typeof value.transfer_enable==="number"&&value.transfer_enable>0)rows.push(t("流量 ")+(preview?value.transfer_enable:value.transfer_enable/1073741824).toLocaleString(currentLocale(),{maximumFractionDigits:3})+" GB");
 if(typeof value.expire_days==="number"&&value.expire_days>0)rows.push(t("有效期 ")+value.expire_days+t(" 天"));
 if(typeof value.plan_validity_days==="number"&&value.plan_validity_days>0)rows.push(t("套餐有效期 ")+value.plan_validity_days+t(" 天"));
 if(typeof value.device_limit==="number"&&value.device_limit>0)rows.push(t("设备额度 +")+value.device_limit);
 if(typeof value.plan_id==="number"&&value.plan_id>0)rows.push(t("套餐权益"));
 if(value.reset_traffic===true)rows.push(t("重置当期流量"));
 return rows.length?<ul className="benefit-list">{rows.map((row,i)=><li key={i}>{row}</li>)}</ul>:<p className="muted">{t("具体权益以到账结果为准。")}</p>
}
export function BenefitsPanel({view,visible,onBusy,onAccountChanged,onClose}:{view:"invite"|"gift"|"withdraw"|"transfer";visible:boolean;onBusy:(v:boolean)=>void;onAccountChanged:()=>void;onClose:()=>void}){
 const [data,setData]=useState<{invite:Invite;config:Config;logs:LogPage}|null>(null),[loading,setLoading]=useState(false),[error,setError]=useState(""),[notice,setNotice]=useState("");
 const [code,setCode]=useState(""),[checked,setChecked]=useState<{code:string;preview:Preview}|null>(null),[receipt,setReceipt]=useState<Receipt|null>(null);
 const [amount,setAmount]=useState(""),[confirm,setConfirm]=useState<"transfer"|"withdraw"|null>(null),[method,setMethod]=useState(""),[account,setAccount]=useState(""),[page,setPage]=useState(1);
 const [busy,setBusy]=useState(false),[link,setLink]=useState(""),[linkError,setLinkError]=useState("");
 const action=useRef(false),generation=useRef(0),linkGeneration=useRef(0);
 const load=useCallback(async(p:number)=>{
  const gen=++generation.current;setLoading(true);
  try{const [invite,config,logs]=await Promise.all([invoke<Invite>("invite_info"),invoke<Config>("invite_config"),invoke<LogPage>("commission_details",{page:p})]);if(gen!==generation.current)return;setData({invite,config,logs});setPage(p);setMethod(m=>config.withdraw_methods.includes(m)?m:config.withdraw_methods[0]??"");}
  catch(e){if(gen===generation.current)setError(t("权益数据加载失败：")+String(e));}
  finally{if(gen===generation.current)setLoading(false);}
 },[]);
 useEffect(()=>{if(visible){setError("");void load(1)}},[visible,load]);
 const firstCode=data?.invite.codes[0]?.code;
 useEffect(()=>{if(!visible||view!=="invite"||!firstCode)return;const rev=++linkGeneration.current;setLink("");setLinkError("");invoke<string>("invite_link",{code:firstCode}).then(url=>{if(rev===linkGeneration.current)setLink(url)}).catch(e=>{if(rev===linkGeneration.current)setLinkError(String(e))});return()=>{linkGeneration.current++}},[visible,view,firstCode]);
 async function run(fn:()=>Promise<void>){if(action.current)return;action.current=true;setBusy(true);onBusy(true);setError("");setNotice("");try{await fn()}catch(e){setError(String(e));setConfirm(null);if(String(e).includes("未确认")){setChecked(null);await load(page)}}finally{action.current=false;setBusy(false);onBusy(false)}}
 async function copy(value:string){try{await navigator.clipboard.writeText(value);setNotice(t("已复制"))}catch(e){setError(t("复制失败，请选中文本手动复制"))}}
 const v=cents(amount),available=data?.invite.stat[4]??0;
 const body=<section className="commerce-view" hidden={!visible}>
 <PageHeader onBack={onClose} hidden={view!=="invite"} title={t("邀请好友")}><ToolButton disabled={busy||loading} onClick={()=>{setError("");void load(page)}}><Icon name="refresh" size={14}/>{loading?t("刷新中…"):t("刷新")}</ToolButton></PageHeader>
 {error&&<p className="inline-error" role="alert">{t(error)}</p>}{notice&&<p role="status" className="commerce-notice">{t(notice)}</p>}
 {view==="invite"&&data&&<div className="metric-grid four">{[[t("已邀请"),String(data.invite.stat[0])],[t("累计返佣"),money(data.invite.stat[1],data.config)],[t("待确认返佣"),money(data.invite.stat[2],data.config)],[t("可用佣金"),money(available,data.config)]].map(([label,value])=><section className="card metric-tile" key={label}><span>{label}</span><strong>{value}</strong></section>)}</div>}
 <div className={view==="invite"?"full-detail invite-detail":"single-form"}>
 <div hidden={view!=="gift"&&view!=="invite"} className="commerce-column"><section hidden={view!=="gift"} className="card commerce-column">
 <label>{t("兑换码")}<input value={code} maxLength={32} spellCheck={false} autoComplete="off" disabled={busy} onChange={e=>{setCode(e.target.value);setChecked(null);setReceipt(null)}} placeholder={t("输入兑换码")}/></label>
 <button disabled={busy||code.trim().length<8} onClick={()=>void run(async()=>{setReceipt(null);setChecked(null);const raw=code.trim();const preview=await invoke<Preview>("gift_check",{raw});setChecked({code:raw,preview})})}>{t("查询礼品卡")}</button>
 {checked&&<div className="catalog-item"><h3>{checked.preview.code_info.template.name}</h3><p>{checked.preview.code_info.template.type_name}</p>{checked.preview.code_info.template.description&&<p>{checked.preview.code_info.template.description}</p>}{checked.preview.code_info.expires_at&&<p>{t("有效至 ")}{date(checked.preview.code_info.expires_at)}</p>}
 {checked.preview.code_info.template.type===3?<p>{t("盲盒奖励以实际兑换结果为准。")}</p>:data&&<Rewards value={checked.preview.reward_preview} currency={data.config} preview/>}
 {checked.preview.conditions.map((c,i)=><p key={i}>{c}</p>)}
 {!checked.preview.can_redeem&&<p role="alert">{checked.preview.reason??t("当前不符合兑换条件")}</p>}
 <button disabled={busy||!checked.preview.can_redeem} onClick={()=>void run(async()=>{const result=await invoke<Receipt>("gift_redeem",{raw:checked.code});setChecked(null);setCode("");setReceipt(result);setNotice(t("兑换成功"));onAccountChanged();await load(page)})}>{t("确认兑换")}</button></div>}
 {receipt&&<div className="catalog-item"><h3>{receipt.template_name}</h3><p>{receipt.message}</p>{data&&<Rewards value={receipt.rewards} currency={data.config} preview={false}/>}</div>}
 </section>
 <section hidden={view!=="invite"} className="card commerce-column"><div className="section-head"><h2>{t("邀请码")}</h2><button className="compact" disabled={busy||!data} onClick={()=>void run(async()=>{await invoke("invite_create");setNotice(t("邀请码已生成"));await load(page)})}>{t("生成邀请码")}</button></div>{data&&<small>{t("返佣比例")} {data.invite.stat[3]}%</small>}{data?.invite.codes.map(c=><div key={c.code} className="catalog-item"><div className="section-head"><strong>{c.code}</strong><button className="secondary compact" onClick={()=>void copy(c.code)}>{t("复制")}</button></div><p>{t("访问 ")}{c.pv}{t(" 次 · ")}{date(c.created_at)}</p><ToolButton disabled={busy} onClick={()=>void run(async()=>{const rev=++linkGeneration.current;setLinkError("");const url=await invoke<string>("invite_link",{code:c.code});if(rev===linkGeneration.current)setLink(url);await copy(url)})}>{t("复制邀请链接")}</ToolButton></div>)}
 {link&&firstCode&&<div className="invite-link-row"><input aria-label={t("邀请链接")} value={link} readOnly onFocus={e=>e.target.select()}/><button className="compact" onClick={()=>void copy(link)}>{t("复制链接")}</button></div>}{linkError&&firstCode&&<p className="inline-error" role="alert">{t(linkError)}</p>}
 {data&&data.invite.codes.length===0&&<p className="muted">{t("暂无邀请码")}</p>}

 </section></div>
 <div hidden={view==="gift"} className="commerce-column"><section hidden={view==="invite"} className="card commerce-column">{data?<><div className="wallet-modal-summary"><span className="muted">{t("可用佣金")}</span><strong>{money(available,data.config)}</strong></div>
 <div className="commerce-column" hidden={view!=="transfer"}><label>{t("划转金额（")}{data.config.currency}）<div className="coupon-row"><input inputMode="decimal" value={amount} disabled={busy||confirm!==null} onChange={e=>setAmount(e.target.value)} placeholder={t("输入金额")}/><button className="secondary" type="button" disabled={busy||confirm!==null||available<=0} onClick={()=>setAmount(String(Math.floor(available/100))+"."+String(available%100).padStart(2,"0"))}>{t("全部")}</button></div></label>
 {confirm==="transfer"?<><p>{t("将 ")}{v!==null?money(v,data.config):""}{t(" 佣金转入账户余额？")}</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>{t("取消")}</button><button disabled={busy||v===null||v>available} onClick={()=>void run(async()=>{if(v===null)return;await invoke("transfer_commission",{amount:v});setConfirm(null);setAmount("");setNotice(t("划转成功"));onAccountChanged();await load(page)})}>{t("确认划转")}</button></div></>:<button disabled={busy||v===null||v>available||confirm!==null} onClick={()=>setConfirm("transfer")}>{t("划转到余额")}</button>}</div>
 <div className="commerce-column" hidden={view!=="withdraw"}>{data.config.withdraw_close===0&&data.config.withdraw_methods.length>0&&<><label>{t("提现方式")}<select value={method} disabled={busy||confirm!==null} onChange={e=>setMethod(e.target.value)}>{data.config.withdraw_methods.map(m=><option key={m} value={m}>{m}</option>)}</select></label><label>{t("提现账户")}<input value={account} disabled={busy||confirm!==null} onChange={e=>setAccount(e.target.value)} placeholder={t("输入收款账户")}/></label>
 {confirm==="withdraw"?<><p>{t("确认提交提现工单？提交不代表已付款。")}</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>{t("取消")}</button><button disabled={busy||!method||!account.trim()} onClick={()=>void run(async()=>{await invoke("request_withdrawal",{method,account});setConfirm(null);setAccount("");setNotice(t("提现工单已提交，请在工单查看"));await load(page)})}>{t("确认申请")}</button></div></>:<button className="secondary" disabled={busy||!method||!account.trim()||available<=0||confirm!==null} onClick={()=>setConfirm("withdraw")}>{t("申请提现")}</button>}</>}{data.config.withdraw_close!==0||data.config.withdraw_methods.length===0?<p className="muted">{t("当前未开放提现")}</p>:null}</div>
 </>:<p role="status">{loading?t("读取返佣数据…"):t("未能读取返佣数据")}</p>}</section>
 <section hidden={view!=="invite"} className="card commerce-column"><h2>{t("返佣明细")}</h2>{data&&<>{data.logs.data.length===0?<p className="muted">{t("暂无返佣记录")}</p>:<div className="traffic-table"><table><thead><tr><th>{t("日期")}</th><th>{t("订单号")}</th><th>{t("订单金额")}</th><th>{t("佣金")}</th></tr></thead><tbody>{data.logs.data.map(l=><tr key={l.id}><td>{date(l.created_at)}</td><td title={l.trade_no}>{l.trade_no}</td><td>{money(l.order_amount,data.config)}</td><td>{money(l.get_amount,data.config)}</td></tr>)}</tbody></table></div>}
 <div className="button-row" hidden={data.logs.total<=10}><button className="secondary" disabled={busy||loading||page<=1} onClick={()=>void load(page-1)}>{t("上一页")}</button><button className="secondary" disabled={busy||loading||page*10>=data.logs.total} onClick={()=>void load(page+1)}>{t("下一页")}</button></div></>}</section></div>
 </div></section>;
 return visible&&view!=="invite"?<Modal variant={view==="gift"?"gift":view==="withdraw"?"withdraw":"transfer"} title={t(view==="gift"?"礼品卡兑换":view==="withdraw"?"申请提现":"划转到余额")} busy={busy} onClose={()=>{setConfirm(null);onClose()}}>{body}</Modal>:body;
}
