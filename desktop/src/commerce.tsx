import type {PanelFeatures} from "./auth";
import {showToast} from "./toast";
import {t} from "./i18n";
import {useCallback,useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import QRCode from "qrcode";
import {Icon,Modal,Segmented,PageHeader,ToolButton} from "./ui";
import {RichText} from "./support";
import {type Account,type Currency,type Plan,money,date,limit,periods,displayTrafficGB,planTitle} from "./account";

type Order={trade_no:string;plan_id:number;plan:{name:string}|null;period:string;status:number;total_amount:number;handling_amount:number|null;balance_amount:number|null;discount_amount:number|null;surplus_amount:number|null;surplus_credit:number|null;created_at:number;paid_at:number|null};
type Method={id:number;name:string;handling_fee_fixed:number|null;handling_fee_percent:number|null};
type Coupon={name:string;type:number;value:number};
type Catalog={currency:Currency;plans:Plan[]};
type State={view:"plans"|"orders"|"recharge";account:Account;catalog:Catalog|null;orders:Order[]};
type Purchase={plan:Plan;period:typeof periods[number][0];price:number;label:string};
type Result={kind:"paid"}|{kind:"qr";value:string}|{kind:"redirect";url:string};
const statusLabel=(n:number)=>[t("待支付"),t("开通中"),t("已取消"),t("已完成"),t("已折抵")][n]??t("未知状态");
const orderName=(o:Order)=>o.period==="topup"?t("余额充值"):o.plan?.name??t("套餐已下架");
const periodLabel=(p:string)=>p==="topup"?t("充值"):t(periods.find(([key])=>key===p)?.[1]??p);
const pending=(o:Order)=>o.status===0||o.status===1;
function quote(total:number,method:Method|undefined){
  if(!Number.isSafeInteger(total)||total<0)return null;
  if(total===0)return 0;
  if(!method)return null;
  const fixed=method.handling_fee_fixed??0,percent=method.handling_fee_percent??0,bps=Math.round(percent*100);
  if(!Number.isSafeInteger(fixed)||fixed<0||!Number.isFinite(percent)||percent<0||percent>100||Math.abs(percent*100-bps)>1e-8)return null;
  const result=Number(BigInt(total)+BigInt(fixed)+(BigInt(total)*BigInt(bps)+5000n)/10000n);
  return Number.isSafeInteger(result)?result:null;
}
function amountCents(raw:string){
  const m=/^(\d+)(?:\.(\d{1,2}))?$/.exec(raw.trim());
  if(!m)return null;
  const cents=Number(m[1])*100+Number((m[2]??"").padEnd(2,"0"));
  return Number.isSafeInteger(cents)&&cents>=100&&cents<=1000000?cents:null;
}
function canReset(plan:Plan,account:Account){return plan.id===account.plan_id&&!account.banned&&account.quota_bytes>0&&(account.expired_at===null||account.expired_at>Date.now()/1000);}
function estimate(coupon:Coupon|null,price:number,member:number){
  if(coupon&&(!Number.isSafeInteger(coupon.value)||coupon.value<0||![1,2].includes(coupon.type)))throw new Error(t("优惠券金额无效"));
  const cut=coupon?Math.min(price,coupon.type===1?coupon.value:Number((BigInt(price)*BigInt(coupon.value)+50n)/100n)):0;
  const discount=Math.min(price-cut,Number((BigInt(price)*BigInt(Math.max(0,member))+50n)/100n));
  return {cut,discount,payable:price-cut-discount};
}
// Some existing catalog descriptions are plain text with leading emoji as
// bullet delimiters. Keep all supplied text, but render the boundaries as
// regular semantic list rows; real HTML stays in the allowlisted renderer.
function PlanFeatureCopy({content}:{content:string}){
  if(!/<[a-z][\s\S]*>/i.test(content)&&/^\s*[🚀⚡🌐📱]/u.test(content)){
    const items=content.trim().split(/\s+(?=[🚀⚡🌐📱])/u).map(v=>v.replace(/^[🚀⚡🌐📱]\uFE0F?\s*/u,"").trim()).filter(Boolean);
    if(items.length>1)return <ul className="plan-feature-list">{items.map((item,i)=><li key={i}><Icon name="check" size={14}/><span>{item}</span></li>)}</ul>;
  }
  return <RichText content={content}/>;
}
export function CommercePanel({view,visible,onBusy,onAccountChanged,onEntitlementChanged,onGift,onOrders,onClose,features}:{features?:PanelFeatures;onEntitlementChanged?:()=>void;view:"plans"|"orders"|"recharge";visible:boolean;onBusy:(v:boolean)=>void;onAccountChanged:()=>void;onGift:()=>void;onOrders:()=>void;onClose:()=>void}){
  const [snapshot,setData]=useState<State|null>(null),[loading,setLoading]=useState(false),[error,setError]=useState(""),[notice,setNotice]=useState("");
  const [filter,setFilter]=useState<"all"|"period"|"onetime"|"reset">("all"),[showOrder,setShowOrder]=useState(false),[orderPanel,setOrderPanel]=useState<"detail"|"payment">("detail");
  const [comparisonPeriod,setComparisonPeriod]=useState<Purchase["period"]>("month_price");
  const [orderQuery,setOrderQuery]=useState(""),[orderStatus,setOrderStatus]=useState("all");
  const [selected,setSelected]=useState<string|null>(null),[detail,setDetail]=useState<Order|null>(null),[detailError,setDetailError]=useState(""),[detailLoading,setDetailLoading]=useState(false);
  const [busy,setBusy]=useState(false),[purchase,setPurchase]=useState<Purchase|null>(null);
  const [code,setCode]=useState(""),[applied,setApplied]=useState<{code:string;coupon:Coupon}|null>(null),[recharge,setRecharge]=useState("");
  const [methods,setMethods]=useState<Method[]|null>(null),[methodsError,setMethodsError]=useState(""),[methodsLoading,setMethodsLoading]=useState(false);
  const [methodId,setMethodId]=useState<number|null>(null),[qr,setQr]=useState<{trade:string;method:number|null;payable:number;image:string}|null>(null),[cancel,setCancel]=useState(false);
  const action=useRef(false),loadGeneration=useRef(0),lastStatus=useRef(new Map<string,number>()),methodGeneration=useRef(0),detailGeneration=useRef(0),detailReading=useRef(false),openedTrade=useRef<string|null>(null);
  const data=snapshot?.view===view?snapshot:null;
  const [catalogFresh,setCatalogFresh]=useState(false);
  const [orderUncertain,setOrderUncertain]=useState(false);
  const observe=useCallback((o:Order)=>{
    const before=lastStatus.current.get(o.trade_no);
    lastStatus.current.set(o.trade_no,o.status);
    if(o.status===3&&before!==undefined&&before!==3){
      onAccountChanged();
      if(o.period!=="topup")onEntitlementChanged?.();
      return true;
    }
    return false;
  },[onAccountChanged,onEntitlementChanged]);
  const loadMethods=useCallback(async()=>{
    const gen=++methodGeneration.current;setMethodsLoading(true);setMethodsError("");setMethods(null);
    try{const list=await invoke<Method[]>("payment_methods");if(gen===methodGeneration.current){setMethods(list);setMethodId(old=>list.some(m=>m.id===old)?old:null)}}
    catch(e){if(gen===methodGeneration.current)setMethodsError(String(e));}
    finally{if(gen===methodGeneration.current)setMethodsLoading(false);}
  },[]);
  useEffect(()=>{if(visible&&(view==="recharge"||view==="orders"&&showOrder&&orderPanel==="payment"))void loadMethods();else{methodGeneration.current++;setMethodsLoading(false);setMethods(null);setMethodsError("")}},[visible,view,showOrder,orderPanel,loadMethods]);
  const load=useCallback(async()=>{
    const gen=++loadGeneration.current;setLoading(true);setCatalogFresh(false);
    try{
      const [account,catalog,orders]=await Promise.all([invoke<Account>("account"),view==="plans"?invoke<Catalog>("catalog"):Promise.resolve(null),invoke<Order[]>("orders")]);
      if(gen!==loadGeneration.current)return false;
      const sorted=[...orders].sort((a,b)=>b.created_at-a.created_at);
      sorted.forEach(observe);
      setData({view,account,catalog,orders:sorted});setCatalogFresh(true);
      setSelected(old=>openedTrade.current??(old&&sorted.some(o=>o.trade_no===old)?old:sorted.find(pending)?.trade_no??sorted[0]?.trade_no??null));
      return true;
    }catch(e){if(gen===loadGeneration.current){setError(t("读取商城失败：")+String(e));if(view==="orders"&&openedTrade.current)setData(prev=>prev?{...prev,view,orders:prev.orders.filter(o=>o.trade_no===openedTrade.current)}:prev);}return false;}
    finally{if(gen===loadGeneration.current)setLoading(false);}
  },[view,observe]);
  useEffect(()=>{if(visible){setError("");void load();}return()=>{loadGeneration.current++;setCatalogFresh(false)}},[visible,load]);
  const readDetail=useCallback(async(trade:string,force=false)=>{
    if(!force&&(detailReading.current||action.current))return;
    const gen=++detailGeneration.current;detailReading.current=true;setDetailLoading(true);
    try{
      const next=await invoke<Order>("order_detail",{tradeNo:trade});
      if(gen!==detailGeneration.current)return;
      if(next.trade_no!==trade)throw new Error(t("订单详情与所选订单不一致"));
      setDetail(next);setDetailError("");if(next.status!==0)setQr(null);
      if(observe(next))void load();
      setData(prev=>prev?{...prev,orders:prev.orders.map(o=>o.trade_no===next.trade_no?next:o)}:prev);
    }catch(e){if(gen===detailGeneration.current)setDetailError(String(e));}
    finally{if(gen===detailGeneration.current){detailReading.current=false;setDetailLoading(false);}}
  },[observe,load]);
  useEffect(()=>{
    if(!visible||!selected)return;
    void readDetail(selected,true);const timer=window.setInterval(()=>void readDetail(selected),10000);
    return ()=>{detailGeneration.current++;detailReading.current=false;clearInterval(timer);};
  },[visible,selected,readDetail]);
  const chosen=detail?.trade_no===selected?detail:null;
  const blocked=data?.orders.some(pending)??true;
  const livePlan=purchase&&data?.catalog?.plans.find(p=>p.id===purchase.plan.id);
  const livePrice=purchase&&livePlan?livePlan[purchase.period]:null;
  const purchaseCurrent=!!purchase&&catalogFresh&&!!livePlan&&Number.isSafeInteger(livePrice)&&livePrice!>=0&&livePrice===purchase.price&&(purchase.period!=="reset_price"||!!data&&canReset(livePlan,data.account));
  useEffect(()=>{
    if(!purchase||!catalogFresh||!livePlan||!Number.isSafeInteger(livePrice)||livePrice!<0)return;
    if(livePrice!==purchase.price){setPurchase({...purchase,plan:livePlan,price:livePrice!});setApplied(null);setError(t("套餐价格或周期已变更，请刷新核对"));}
    else if(livePlan!==purchase.plan)setPurchase({...purchase,plan:livePlan});
  },[purchase,catalogFresh,livePlan,livePrice]);
  const selectedMethod=methods?.find(m=>m.id===methodId);
  const payable=chosen?quote(chosen.total_amount,selectedMethod):null;
  const purchaseEstimate=purchase?estimate(applied?.coupon??null,purchase.price,data?.account.discount_percent??0):null;
  async function run(fn:()=>Promise<void>){
    if(action.current)return;
    action.current=true;detailGeneration.current++;detailReading.current=false;setDetailLoading(false);setBusy(true);onBusy(true);setError("");setNotice("");
    try{await fn();}
    catch(e){setError(String(e));}
    finally{action.current=false;setBusy(false);onBusy(false);}
  }
  async function refreshAfter(trade?:string){
    await load();
    if(trade){
      openedTrade.current=trade;setSelected(trade);setShowOrder(true);
      await readDetail(trade,true);
    }
    onAccountChanged();
  }
  const acknowledgeOrder=async()=>{await run(async()=>{if(await load()) {setOrderUncertain(false);setPurchase(null);setRecharge("");}})};
  const uncertainOrderNotice=orderUncertain&&<div className="inline-error" role="alert"><span>{t("上次订单创建结果未确认，请核对订单后再操作。")}</span>{view==="orders"?<ToolButton disabled={busy||loading||!catalogFresh} onClick={()=>void acknowledgeOrder()}>{t("已核对，重新操作")}</ToolButton>:<ToolButton disabled={busy} onClick={()=>{setPurchase(null);onOrders()}}>{t("查看订单")}</ToolButton>}</div>;
  function openOrder(order:Order,panel:"detail"|"payment",confirmCancel=false){openedTrade.current=order.trade_no;setQr(null);setCancel(confirmCancel);setDetailError("");if(selected===order.trade_no)void readDetail(order.trade_no,true);else{setDetail(null);setDetailLoading(true)}setSelected(order.trade_no);setOrderPanel(panel);setShowOrder(true);setMethodId(null);setError("");setNotice("");}
  function closeOrder(){openedTrade.current=null;setShowOrder(false);setCancel(false);setQr(null);}
  function pick(p:Purchase){setPurchase(p);setCode("");setApplied(null);setError("");setNotice("");}
  const currency=data?.account.currency;
  const eligible=(plan:Plan)=>periods.filter(([key])=>Number.isSafeInteger(plan[key])&&plan[key]!>=0&&(key!=="reset_price"||!!data&&canReset(plan,data.account))&&(filter==="all"||(filter==="period"&&key!=="onetime_price"&&key!=="reset_price")||(filter==="onetime"&&key==="onetime_price")||(filter==="reset"&&key==="reset_price")));
  const shownPlans=data?.catalog?.plans.filter(plan=>eligible(plan).length>0)??[];
  const recurringOptions=periods.filter(([key])=>key!=="onetime_price"&&key!=="reset_price"&&shownPlans.some(plan=>eligible(plan).some(([p])=>p===key)));
  const activePeriod=recurringOptions.some(([key])=>key===comparisonPeriod)?comparisonPeriod:recurringOptions[0]?.[0];
  function displayOffer(plan:Plan){const choices=eligible(plan);const recurring=choices.some(([key])=>key!=="onetime_price"&&key!=="reset_price");return recurring&&activePeriod?choices.find(([key])=>key===activePeriod):choices[0];}

  const shownOrders=data?.orders.filter(o=>(features?.orders!==false||pending(o))&&(orderStatus==="all"||orderStatus==="pending"&&o.status===0||orderStatus==="complete"&&o.status===3||orderStatus==="cancelled"&&o.status===2)&&[orderName(o),o.trade_no].some(v=>v.toLowerCase().includes(orderQuery.trim().toLowerCase())))??[];
  const body=<section className="commerce-view" hidden={!visible}>
    <PageHeader onBack={view==="orders"?onClose:undefined} hidden={view==="recharge"} title={t(view==="orders"?"订单记录":"套餐")} subtitle={view==="plans"&&data?shownPlans.length+" "+t("个套餐"):undefined}><ToolButton disabled={busy||loading} onClick={()=>{setError("");void load();}}><Icon name="refresh" size={14}/>{loading?t("刷新中…"):t("刷新")}</ToolButton>{view==="plans"&&features?.gift_card!==false&&<ToolButton onClick={onGift}>{t("礼品卡兑换")} <Icon name="chevron" size={15}/></ToolButton>}</PageHeader>
    {error&&<p className="inline-error" role="alert">{t(error)}</p>}
    {!purchase&&uncertainOrderNotice}
    {!data&&loading&&<section className="card" role="status">{t("正在读取商城…")}</section>}
    {data&&currency&&<>
      <div className="commerce-page-body">
        <section className="commerce-column" hidden={view!=="plans"}>
          <div className="catalog-toolbar"><div className="section-head catalog-filter"><Segmented label={t("套餐")} options={[{value:"all",label:t("全部")},{value:"period",label:t("周期")},{value:"onetime",label:t("一次性")},{value:"reset",label:t("流量重置")}]} value={filter} onChange={setFilter}/></div>
          {recurringOptions.length>1&&filter!=="onetime"&&filter!=="reset"&&<div className="plan-comparison"><Segmented label={t("选择付款周期")} options={recurringOptions.map(([value,label])=>({value,label:t(label)}))} value={activePeriod!} onChange={setComparisonPeriod}/></div>}</div>
          {data.catalog?.plans.length===0&&<p>{t("暂无可购买套餐")}</p>}
          {blocked&&<p className="muted">{t("请先处理待支付或开通中的订单。")}</p>}
          <div className="catalog-grid">{shownPlans.map(plan=>{const offer=displayOffer(plan);return <article className={"card catalog-item plan-card"+(data.account.plan_id===plan.id?" current-plan":"")} key={plan.id}>
            <div className="plan-heading"><h2>{planTitle(plan.name)}</h2><div className="plan-head-badges">{eligible(plan)[0][0]==="onetime_price"||eligible(plan)[0][0]==="reset_price"?<span className="node-tag plan-kind">{t(eligible(plan)[0][0]==="onetime_price"?"一次性":"流量重置")}</span>:null}{data.account.plan_id===plan.id&&<span className="status-chip success">{t("当前套餐")}</span>}</div></div><div className="plan-price"><strong>{offer?money(plan[offer[0]]!,currency):"—"}</strong><small>{t(offer?.[1]??recurringOptions.find(([key])=>key===activePeriod)?.[1]??"")}</small></div><dl className="plan-details"><div><dt><Icon name="sliders" size={14}/>{t("流量")}</dt><dd title={plan.transfer_enable+" GB"}>{displayTrafficGB(plan.transfer_enable)}</dd></div><div><dt><Icon name="user" size={14}/>{t("设备限制")}</dt><dd>{limit(plan.device_limit,"IP")}</dd></div><div><dt><Icon name="zap" size={14}/>{t("速度限制")}</dt><dd>{limit(plan.speed_limit,"Mbps")}</dd></div></dl>
            <div className="plan-feature-copy">{plan.content&&<PlanFeatureCopy content={plan.content}/>}</div>
            <button className={data.account.plan_id===plan.id?"":"secondary"} disabled={!offer||busy||loading||blocked||orderUncertain||!catalogFresh||!!error} onClick={()=>{if(!offer)return;const [key,label]=offer;pick({plan,period:key,price:plan[key]!,label})}}>{t(offer?"选择套餐":"暂无该周期")}</button>
          </article>})}</div>{shownPlans.length===0&&<p className="card empty-state">{t("未匹配到套餐")}</p>}
          {purchase&&visible&&view==="plans"&&<Modal variant="purchase" title={t("购买套餐")} busy={busy} onClose={()=>setPurchase(null)} error={error}>
 <div className="purchase-layout"><section className="purchase-options"><h3>{t("选择付款周期")}</h3><div className="period-list">{eligible(purchase.plan).map(([key,label])=><button key={key} className="secondary period" disabled={busy} aria-pressed={purchase.period===key} onClick={()=>pick({plan:purchase.plan,period:key,price:purchase.plan[key]!,label})}><span>{t(label)}</span><span className="period-cost"><strong>{money(purchase.plan[key]!,currency)}</strong>{purchase.period===key&&<Icon name="check" size={16}/>}</span></button>)}</div>
 <label>{t("优惠券（选填）")}<div className="coupon-row"><input autoComplete="off" maxLength={64} value={code} disabled={busy} onChange={e=>{setCode(e.target.value);setApplied(null);}} placeholder={t("优惠券（选填）")}/><button className="secondary" disabled={busy||loading||!purchaseCurrent||!code.trim()||applied?.code===code.trim()} onClick={()=>void run(async()=>{setApplied({code:code.trim(),coupon:await invoke<Coupon>("check_coupon",{code:code.trim(),planId:purchase.plan.id,period:purchase.period})});})}>{applied?t("已应用"):t("验证")}</button></div></label></section>
 <section className="purchase-summary"><h2>{t("订单摘要")}</h2><dl className="order-detail"><div><dt>{t("套餐")}</dt><dd>{planTitle(purchase.plan.name)}</dd></div><div><dt>{t("付款周期")}</dt><dd>{t(purchase.label)}</dd></div><div><dt>{t("原价")}</dt><dd>{money(purchase.price,currency)}</dd></div><div><dt>{t("优惠")}</dt><dd>{money(purchaseEstimate?.cut??0,currency)}</dd></div>{purchaseEstimate&&<div><dt>{t("会员减免")}</dt><dd>{money(purchaseEstimate.discount,currency)}</dd></div>}</dl><div className="purchase-total"><span className="muted">{t("预计订单金额")}</span><strong>{money(purchaseEstimate?.payable??purchase.price,currency)}</strong></div><p className="muted">{t("创建订单时后端核算优惠和余额，付款前核对实际应付金额。")}</p></section></div>
 {uncertainOrderNotice}<div className="purchase-footer">{(!catalogFresh||orderUncertain)&&!loading&&<ToolButton disabled={busy} onClick={()=>void load()}>{t("重试")}</ToolButton>}{catalogFresh&&(!livePlan||!Number.isSafeInteger(livePrice)||livePrice!<0)&&<p role="alert">{t("套餐价格或周期已变更，请刷新核对")}</p>}<button disabled={busy||blocked||loading||orderUncertain||!purchaseCurrent||!!(code.trim()&&applied?.code!==code.trim())} onClick={()=>void run(async()=>{
              try{
                if(applied){const current=await invoke<Coupon>("check_coupon",{code:applied.code,planId:purchase.plan.id,period:purchase.period});if(current.type!==applied.coupon.type||current.value!==applied.coupon.value){setApplied({code:applied.code,coupon:current});throw new Error(t("优惠金额已更新，请重新确认"));}}
                const trade=await invoke<string>("create_order",{planId:purchase.plan.id,period:purchase.period,couponCode:applied?.code??null,expectedPrice:purchase.price});
                lastStatus.current.set(trade,0);setPurchase(null);showToast("订单已创建","success");setOrderPanel("payment");setMethodId(null);await refreshAfter(trade);onOrders();
              }catch(e){if(String(e).includes("未确认")||String(e).includes("未返回订单号"))setOrderUncertain(true);await refreshAfter();throw e;}
            })}>{busy?t("处理中…"):t("确认创建订单")}</button></div></Modal>}
        </section>
          <section hidden={view!=="recharge"} className="card commerce-column single-form"><div className="form-field"><span>{t("快捷金额")}</span><div className="recharge-presets" role="group" aria-label={t("快捷金额")}>{[10,30,50,100,200,500].map(amount=><button className="secondary" key={amount} aria-pressed={amountCents(recharge)===amount*100} disabled={busy} onClick={()=>setRecharge(String(amount))}>{money(amount*100,currency)}</button>)}</div></div>
            <label>{t("充值金额（")}{currency.currency}）<input inputMode="decimal" placeholder="1–10,000" value={recharge} disabled={busy} onChange={e=>setRecharge(e.target.value)}/></label>
            <button disabled={busy||loading||blocked||orderUncertain||!catalogFresh||!!error||(!methods||methods.length===0)||amountCents(recharge)===null} onClick={()=>void run(async()=>{
              const amount=amountCents(recharge);if(amount===null)throw new Error(t("请输入正确的充值金额"));
              try{const trade=await invoke<string>("create_topup",{amountCents:amount});lastStatus.current.set(trade,0);setRecharge("");showToast("充值订单已创建","success");setOrderPanel("payment");setMethodId(null);await refreshAfter(trade);onOrders();}catch(e){if(String(e).includes("未确认")||String(e).includes("未返回订单号"))setOrderUncertain(true);await refreshAfter();throw e;}
            })}>{t("创建充值订单")}</button>
            {(orderUncertain||!catalogFresh||!!error)&&!loading&&<ToolButton disabled={busy} onClick={()=>{setError("");void load()}}>{t("重试")}</ToolButton>}{methodsError?<p role="alert">{t(methodsError)} <ToolButton disabled={methodsLoading} onClick={()=>void loadMethods()}>{t("重试")}</ToolButton></p>:methodsLoading?<p>{t("加载中…")}</p>:methods?.length===0&&<p className="muted">{t("暂无可用支付渠道")}</p>}
          </section>
        <section hidden={view!=="orders"} className="commerce-column order-history">
          <div className="history-tools"><label className="search-field"><Icon name="search" size={16}/><input aria-label={t("搜索订单")} placeholder={t("搜索订单")} value={orderQuery} onChange={e=>setOrderQuery(e.target.value)}/></label><Segmented label={t("订单状态")} options={[{value:"all",label:t("全部")},{value:"pending",label:t("待支付")},{value:"complete",label:t("已完成")},{value:"cancelled",label:t("已取消")}]} value={orderStatus} onChange={setOrderStatus}/></div>
          {shownOrders.length===0&&<p className="card empty-state">{t(data.orders.length===0?"暂无订单":"暂无记录")}</p>}
          <small className="muted">{shownOrders.length} {t("笔订单")}</small><div className="order-list">{shownOrders.map(o=><article className="card history-row order-card" key={o.trade_no}>
 <button className="order-identity" disabled={busy} onClick={()=>openOrder(o,"detail")}><strong>{orderName(o)}</strong><small>{date(o.created_at)} · {periodLabel(o.period)}</small><small title={o.trade_no}>{o.trade_no}</small></button><strong className="order-price">{money(o.total_amount+(o.handling_amount??0),currency)}</strong><span className={"status-chip "+(o.status===3?"success":o.status===0?"warning":"neutral")}>{statusLabel(o.status)}</span><div className="order-card-actions">{o.status===0?<><ToolButton disabled={busy} onClick={()=>openOrder(o,"detail",true)}>{t("取消订单")}</ToolButton><button className="compact" disabled={busy} onClick={()=>openOrder(o,"payment")}>{t("继续支付")}</button></>:<ToolButton disabled={busy} onClick={()=>openOrder(o,"detail")}>{t("查看详情")} <Icon name="chevron" size={15}/></ToolButton>}</div>
 </article>)}</div>
          {showOrder&&selected&&!chosen&&visible&&view==="orders"&&<Modal variant="order" title={t("订单详情")} busy={busy} onClose={closeOrder} error={detailError}>{detailError?<ToolButton disabled={busy||detailLoading} onClick={()=>void readDetail(selected,true)}>{t("重试")}</ToolButton>:<p role="status">{t("正在读取订单详情…")}</p>}</Modal>}
          {chosen&&showOrder&&visible&&view==="orders"&&(orderPanel!=="payment"||chosen.status!==0)&&<Modal variant="order" title={t("订单详情")} busy={busy} onClose={closeOrder} error={detailError||error} notice={notice}><div className="commerce-column">{detailError&&<ToolButton disabled={busy||detailLoading} onClick={()=>void readDetail(chosen.trade_no,true)}>{t("重试")}</ToolButton>}
            <div className="payment-summary"><div><h3>{orderName(chosen)}</h3><strong>{money(chosen.total_amount+(chosen.handling_amount??0),currency)}</strong></div><span className={"status-chip "+(chosen.status===3?"success":chosen.status===0?"warning":"neutral")}>{statusLabel(chosen.status)}</span></div>
            <dl className="order-detail"><div><dt>{t("订单号")}</dt><dd title={chosen.trade_no}>{chosen.trade_no}</dd></div><div><dt>{t("周期")}</dt><dd>{periodLabel(chosen.period)}</dd></div>
              <div><dt>{t("余额抵扣")}</dt><dd>{money(chosen.balance_amount??0,currency)}</dd></div><div><dt>{t("优惠减免")}</dt><dd>{money(chosen.discount_amount??0,currency)}</dd></div><div><dt>{t("旧套餐折抵")}</dt><dd>{money((chosen.surplus_amount??0)-(chosen.surplus_credit??0),currency)}</dd></div>
              <div><dt>{t("订单金额")}</dt><dd>{money(chosen.total_amount,currency)}</dd></div>
              {chosen.status!==0&&<div><dt>{t("支付手续费")}</dt><dd>{money(chosen.handling_amount??0,currency)}</dd></div>}
            </dl>
{chosen.status===0&&<>{cancel?<div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setCancel(false)}>{t("返回")}</button><button disabled={busy||detailLoading||!!detailError} onClick={()=>void run(async()=>{try{await invoke("cancel_order",{tradeNo:chosen.trade_no});setCancel(false);setQr(null);showToast("订单已取消","success");}finally{await refreshAfter(chosen.trade_no);}})}>{t("确认取消订单")}</button></div>:<div className="button-row"><button className="secondary" disabled={busy||detailLoading||!!detailError} onClick={()=>setCancel(true)}>{t("取消订单")}</button><button disabled={busy||detailLoading||!!detailError} onClick={()=>{setOrderPanel("payment");setMethodId(null)}}>{t("继续支付")}</button></div>}</>}
          </div></Modal>}
 {chosen&&showOrder&&visible&&view==="orders"&&orderPanel==="payment"&&chosen.status===0&&<Modal variant="payment" title={t("完成支付")} busy={busy} onClose={closeOrder} error={detailError||error} notice={notice}><div className="commerce-column payment-layout">{!catalogFresh&&!loading&&<ToolButton disabled={busy} onClick={()=>{setError("");void load()}}>{t("重试")}</ToolButton>}{detailError&&<ToolButton disabled={busy||detailLoading} onClick={()=>void readDetail(chosen.trade_no,true)}>{t("重试")}</ToolButton>}
 <div className="payment-summary"><div><span className="muted">{t(payable===null?"订单金额":"需支付")}</span><strong>{money(payable??chosen.total_amount,currency)}</strong>{payable!==null&&payable!==chosen.total_amount&&<small>{t("支付手续费")} {money(payable-chosen.total_amount,currency)}</small>}</div><small title={chosen.trade_no}>{chosen.trade_no}</small></div>
 {chosen.total_amount>0&&<><h3>{t("支付方式")}</h3>{methodsError?<p role="alert">{t(methodsError)} <ToolButton disabled={methodsLoading} onClick={()=>void loadMethods()}>{t("重试")}</ToolButton></p>:methodsLoading?<p>{t("加载中…")}</p>:methods?.length?<div className="payment-methods" role="group" aria-label={t("支付方式")}>{methods.map(m=><button key={m.id} className="secondary payment-method" disabled={busy} aria-pressed={methodId===m.id} onClick={()=>{if(methodId!==m.id){setQr(null);setNotice("");}setMethodId(m.id)}}><span>{m.name}</span>{methodId===m.id&&<Icon name="check" size={16}/>}</button>)}</div>:<p className="muted">{t("暂无可用支付渠道。")}</p>}</>}
 <div className="payment-balance"><span>{t("账户余额")}</span><strong>{money(data.account.balance_cents,currency)}</strong></div>
 {chosen.balance_amount!==null&&chosen.balance_amount>0&&<small className="muted">{t("余额抵扣")} {money(chosen.balance_amount,currency)}</small>}
 {qr?.trade===chosen.trade_no&&qr.method===methodId&&qr.payable===payable&&<div className="payment-qr"><img src={qr.image} alt={t("付款二维码")}/><p>{t("扫码支付后刷新订单状态。")}</p></div>}
               <button disabled={busy||detailLoading||!!detailError||loading||!catalogFresh||payable===null||chosen.total_amount>0&&(methodsLoading||!!methodsError)} onClick={()=>void run(async()=>{
                if(payable===null)return;
                try{const result=await invoke<Result>("checkout_order",{tradeNo:chosen.trade_no,method:chosen.total_amount===0?null:methodId,expectedPayable:payable});
                  if(result.kind==="qr"){const image=await QRCode.toDataURL(result.value,{width:240,margin:3});setQr({trade:chosen.trade_no,method:methodId,payable,image});setNotice(t("付款码已生成，等待支付。"));}
                  else if(result.kind==="redirect"){setNotice(t("支付页面已在系统浏览器打开，付款后返回查看订单。"));}
                  else{setNotice(t("订单结算请求已确认，正在核对订单状态。"));}
                }finally{await refreshAfter(chosen.trade_no);}
              })}>{busy?t("处理中…"):chosen.total_amount===0?t("确认结算"):t("继续支付")}</button>
 </div></Modal>}
        </section>
      </div>
    </>}
  </section>;
  return visible&&view==="recharge"?<Modal variant="recharge" title={t("余额充值")} busy={busy} onClose={onClose}>{body}</Modal>:body;
}
