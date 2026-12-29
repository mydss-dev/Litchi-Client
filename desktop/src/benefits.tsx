import {useCallback,useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {date,money,type Currency} from "./account";
type Preview={code_info:{template:{name:string;description:string|null;type:number;type_name:string};expires_at:number|null};reward_preview:Record<string,unknown>;can_redeem:boolean;reason:string|null;conditions:string[]};
type Receipt={message:string;rewards:Record<string,unknown>;template_name:string};
type Invite={codes:{code:string;pv:number;created_at:number}[];stat:[number,number,number,number,number]};
type Config=Currency&{withdraw_methods:string[];withdraw_close:number};
type LogPage={data:{id:number;order_amount:number;get_amount:number;trade_no:string;created_at:number}[];total:number};
const cents=(text:string)=>{const m=/^(\d+)(?:\.(\d{1,2}))?$/.exec(text.trim());if(!m)return null;const v=Number(m[1])*100+Number((m[2]??"").padEnd(2,"0"));return Number.isSafeInteger(v)&&v>0?v:null;};
function Rewards({value,currency,preview}:{value:Record<string,unknown>;currency:Currency;preview:boolean}){
 const rows:string[]=[];
 if(typeof value.balance==="number"&&value.balance>0)rows.push("余额 "+money(value.balance,currency));
 if(typeof value.transfer_enable==="number"&&value.transfer_enable>0)rows.push("流量 "+(preview?value.transfer_enable:value.transfer_enable/1073741824).toLocaleString("zh-CN",{maximumFractionDigits:3})+" GB");
 if(typeof value.expire_days==="number"&&value.expire_days>0)rows.push("有效期 "+value.expire_days+" 天");
 if(typeof value.plan_validity_days==="number"&&value.plan_validity_days>0)rows.push("套餐有效期 "+value.plan_validity_days+" 天");
 if(typeof value.device_limit==="number"&&value.device_limit>0)rows.push("设备额度 +"+value.device_limit);
 if(typeof value.plan_id==="number"&&value.plan_id>0)rows.push("套餐权益");
 if(value.reset_traffic===true)rows.push("重置当期流量");
 return rows.length?<ul className="benefit-list">{rows.map((row,i)=><li key={i}>{row}</li>)}</ul>:<p className="muted">具体权益以到账结果为准。</p>
}
export function BenefitsPanel({visible,onBusy,onAccountChanged}:{visible:boolean;onBusy:(v:boolean)=>void;onAccountChanged:()=>void}){
 const [data,setData]=useState<{invite:Invite;config:Config;logs:LogPage}|null>(null),[loading,setLoading]=useState(false),[error,setError]=useState(""),[notice,setNotice]=useState("");
 const [code,setCode]=useState(""),[checked,setChecked]=useState<{code:string;preview:Preview}|null>(null),[receipt,setReceipt]=useState<Receipt|null>(null);
 const [amount,setAmount]=useState(""),[confirm,setConfirm]=useState<"transfer"|"withdraw"|null>(null),[method,setMethod]=useState(""),[account,setAccount]=useState(""),[page,setPage]=useState(1);
 const [busy,setBusy]=useState(false),[link,setLink]=useState("");
 const action=useRef(false),generation=useRef(0);
 const load=useCallback(async(p:number)=>{
  const gen=++generation.current;setLoading(true);
  try{const [invite,config,logs]=await Promise.all([invoke<Invite>("invite_info"),invoke<Config>("invite_config"),invoke<LogPage>("commission_details",{page:p})]);if(gen!==generation.current)return;setData({invite,config,logs});setPage(p);setMethod(m=>config.withdraw_methods.includes(m)?m:config.withdraw_methods[0]??"");}
  catch(e){if(gen===generation.current)setError("权益数据加载失败："+String(e));}
  finally{if(gen===generation.current)setLoading(false);}
 },[]);
 useEffect(()=>{if(visible){setError("");void load(1)}},[visible,load]);
 async function run(fn:()=>Promise<void>){if(action.current)return;action.current=true;setBusy(true);onBusy(true);setError("");setNotice("");try{await fn()}catch(e){setError(String(e));setConfirm(null);if(String(e).includes("未确认")){setChecked(null);await load(page)}}finally{action.current=false;setBusy(false);onBusy(false)}}
 async function copy(value:string){try{await navigator.clipboard.writeText(value);setNotice("已复制")}catch(e){setError("复制失败，请选中文本手动复制")}}
 const v=cents(amount),available=data?.invite.stat[4]??0;
 return <section className="commerce-view" hidden={!visible}>
 <div className="section-head"><h1>权益与邀请</h1><button className="secondary compact" disabled={busy||loading} onClick={()=>{setError("");void load(page)}}>{loading?"刷新中…":"刷新"}</button></div>
 {error&&<p className="inline-error" role="alert">{error}</p>}{notice&&<p role="status" className="commerce-notice">{notice}</p>}
 <div className="commerce-grid">
 <div className="commerce-column"><section className="card commerce-column">
 <h2>礼品卡兑换</h2><label>兑换码<input value={code} maxLength={32} spellCheck={false} autoComplete="off" disabled={busy} onChange={e=>{setCode(e.target.value);setChecked(null);setReceipt(null)}} placeholder="输入兑换码"/></label>
 <button disabled={busy||code.trim().length<8} onClick={()=>void run(async()=>{setReceipt(null);setChecked(null);const raw=code.trim();const preview=await invoke<Preview>("gift_check",{raw});setChecked({code:raw,preview})})}>查询礼品卡</button>
 {checked&&<div className="catalog-item"><h3>{checked.preview.code_info.template.name}</h3><p>{checked.preview.code_info.template.type_name}</p>{checked.preview.code_info.template.description&&<p>{checked.preview.code_info.template.description}</p>}{checked.preview.code_info.expires_at&&<p>有效至 {date(checked.preview.code_info.expires_at)}</p>}
 {checked.preview.code_info.template.type===3?<p>盲盒奖励以实际兑换结果为准。</p>:data&&<Rewards value={checked.preview.reward_preview} currency={data.config} preview/>}
 {checked.preview.conditions.map((c,i)=><p key={i}>{c}</p>)}
 {!checked.preview.can_redeem&&<p role="alert">{checked.preview.reason??"当前不符合兑换条件"}</p>}
 <button disabled={busy||!checked.preview.can_redeem} onClick={()=>void run(async()=>{const result=await invoke<Receipt>("gift_redeem",{raw:checked.code});setChecked(null);setCode("");setReceipt(result);setNotice("兑换成功");onAccountChanged();await load(page)})}>确认兑换</button></div>}
 {receipt&&<div className="catalog-item"><h3>{receipt.template_name}</h3><p>{receipt.message}</p>{data&&<Rewards value={receipt.rewards} currency={data.config} preview={false}/>}</div>}
 </section>
 <section className="card commerce-column"><h2>邀请码</h2>{data?.invite.codes.map(c=><div key={c.code} className="catalog-item"><div className="section-head"><strong>{c.code}</strong><button className="secondary compact" onClick={()=>void copy(c.code)}>复制</button></div><p>访问 {c.pv} 次 · {date(c.created_at)}</p><button className="secondary" disabled={busy} onClick={()=>void run(async()=>{const url=await invoke<string>("invite_link",{code:c.code});setLink(url);await copy(url)})}>复制邀请链接</button></div>)}
 {link&&<input aria-label="邀请链接" value={link} readOnly onFocus={e=>e.target.select()}/>}
 {data&&data.invite.codes.length===0&&<p className="muted">暂无邀请码</p>}
 <button disabled={busy||!data} onClick={()=>void run(async()=>{await invoke("invite_create");setNotice("邀请码已生成");await load(page)})}>生成邀请码</button>
 </section></div>
 <div className="commerce-column"><section className="card commerce-column"><h2>邀请返佣</h2>{data?<><dl className="data-grid"><div><dt>已邀请</dt><dd>{data.invite.stat[0]}</dd></div><div><dt>返佣比例</dt><dd>{data.invite.stat[3]}%</dd></div><div><dt>累计返佣</dt><dd>{money(data.invite.stat[1],data.config)}</dd></div><div><dt>待确认返佣</dt><dd>{money(data.invite.stat[2],data.config)}</dd></div><div><dt>可用佣金</dt><dd>{money(available,data.config)}</dd></div></dl>
 <label>划转金额（{data.config.currency}）<input inputMode="decimal" value={amount} disabled={busy||confirm!==null} onChange={e=>setAmount(e.target.value)} placeholder="输入金额"/></label>
 {confirm==="transfer"?<><p>将 {v!==null?money(v,data.config):""} 佣金转入账户余额？</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>取消</button><button disabled={busy||v===null||v>available} onClick={()=>void run(async()=>{if(v===null)return;await invoke("transfer_commission",{amount:v});setConfirm(null);setAmount("");setNotice("划转成功");onAccountChanged();await load(page)})}>确认划转</button></div></>:<button disabled={busy||v===null||v>available||confirm!==null} onClick={()=>setConfirm("transfer")}>划转到余额</button>}
 {data.config.withdraw_close===0&&data.config.withdraw_methods.length>0&&<><h3>申请提现</h3><label>提现方式<select value={method} disabled={busy||confirm!==null} onChange={e=>setMethod(e.target.value)}>{data.config.withdraw_methods.map(m=><option key={m} value={m}>{m}</option>)}</select></label><label>提现账户<input value={account} disabled={busy||confirm!==null} onChange={e=>setAccount(e.target.value)} placeholder="输入收款账户"/></label>
 {confirm==="withdraw"?<><p>确认提交提现工单？提交不代表已付款。</p><div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setConfirm(null)}>取消</button><button disabled={busy||!method||!account.trim()} onClick={()=>void run(async()=>{await invoke("request_withdrawal",{method,account});setConfirm(null);setAccount("");setNotice("提现工单已提交，请在帮助与工单查看");await load(page)})}>确认申请</button></div></>:<button className="secondary" disabled={busy||!method||!account.trim()||available<=0||confirm!==null} onClick={()=>setConfirm("withdraw")}>申请提现</button>}</>}
 </>:<p role="status">{loading?"读取返佣数据…":"未能读取返佣数据"}</p>}</section>
 <section className="card commerce-column"><h2>返佣明细</h2>{data&&<>{data.logs.data.length===0?<p className="muted">暂无返佣记录</p>:data.logs.data.map(l=><div className="catalog-item" key={l.id}><div className="section-head"><strong>{money(l.get_amount,data.config)}</strong><small>{date(l.created_at)}</small></div><p>订单金额 {money(l.order_amount,data.config)}</p><p className="plain-content">{l.trade_no}</p></div>)}
 <div className="button-row"><button className="secondary" disabled={busy||loading||page<=1} onClick={()=>void load(page-1)}>上一页</button><button className="secondary" disabled={busy||loading||page*10>=data.logs.total} onClick={()=>void load(page+1)}>下一页</button></div></>}</section></div>
 </div></section>
}
