import {t} from "./i18n";
import {useMemo,useState} from "react";
import {Icon,PageHeader,ToolButton,CompactSelect} from "./ui";
import {NodeIdentity,regionFor} from "./region";
export type Node={id:number;name:string;protocol:string};
export type DelayResult={id:number;delay_ms:number|null;error:string|null};
export const protocolLabel=(p:string)=>({vless:"Vless",vmess:"Vmess",shadowsocks:"Shadowsocks",trojan:"Trojan",hysteria:"Hysteria",hysteria2:"Hysteria2",anytls:"AnyTLS",tuic:"TUIC",socks:"SOCKS",http:"HTTP"} as Record<string,string>)[p.toLowerCase()]??p;
export function delayCategory(value:DelayResult|undefined){return !value?"untested":value.delay_ms===null?"failed":value.delay_ms<120?"fast":value.delay_ms<250?"fair":"slow"}
export function DelayBadge({value,pending=false}:{value:DelayResult|undefined;pending?:boolean}){
 const category=pending?"untested":delayCategory(value);
 return <span className={"delay-badge "+category} title={value?.error??undefined}><svg viewBox="0 0 16 16" aria-hidden="true" width="15" height="15" fill="currentColor"><rect x="1" y="10" width="3" height="5" rx="1"/><rect x="6" y="6" width="3" height="9" rx="1"/><rect x="11" y="2" width="3" height="13" rx="1"/></svg>{pending?t("测速中"):value?.delay_ms!=null?(value.delay_ms===0?"<1 ms":value.delay_ms+" ms"):value?t("失败"):t("未测速")}</span>
}
export function NodePicker({nodes,selected,disabled,testing,results,pending,onChoose,onTest,onCancel,onRefresh}:{nodes:Node[];selected:number|null;disabled:boolean;testing:boolean;results:Record<number,DelayResult>;pending:Set<number>;onChoose:(id:number)=>void;onTest:(ids:number[])=>void;onCancel:()=>void;onRefresh?:()=>void}){
 const [search,setSearch]=useState(""),[protocol,setProtocol]=useState(""),[sort,setSort]=useState(false),[region,setRegion]=useState(""),[delay,setDelay]=useState(""),[batch,setBatch]=useState(false);
 const [checked,setChecked]=useState<Set<number>>(new Set());
 const protocols=useMemo(()=>Array.from(new Set(nodes.map(n=>n.protocol))).sort(),[nodes]);
 const groups=useMemo(()=>{const map=new Map<string,{key:string;label:string;count:number}>();for(const n of nodes){const r=regionFor(n.name);const key=r?.key??"other";const a=map.get(key);map.set(key,{key,label:r?.label??"其他",count:(a?.count??0)+1})}return [...map.values()]},[nodes]);
 const filtered=useMemo(()=>{let list=nodes.filter(n=>(!protocol||n.protocol===protocol)&&(!region||(regionFor(n.name)?.key??"other")===region)&&(!delay||delayCategory(results[n.id])===delay)&&n.name.toLowerCase().includes(search.trim().toLowerCase()));if(sort)list=[...list].sort((a,b)=>(results[a.id]?.delay_ms??Infinity)-(results[b.id]?.delay_ms??Infinity)||a.id-b.id);return list},[nodes,protocol,search,sort,region,delay,results]);
 const delayOptions=[["","全部延迟"],["fast","快"],["fair","良"],["slow","慢"],["failed","失败"],["untested","未测速"]] as const;
 return <section className="nodes-view">
 <PageHeader title={t("节点")} subtitle={nodes.length+t(" 个节点")}>{onRefresh&&<ToolButton disabled={disabled||testing} onClick={onRefresh}><Icon name="refresh" size={14}/>{t("刷新节点")}</ToolButton>}</PageHeader>
 <div className="node-tools">
  <div className="node-tools-top"><label className="search-field"><Icon name="search" size={16}/><input aria-label={t("搜索节点")} placeholder={t("搜索节点")} value={search} onChange={e=>setSearch(e.target.value)}/></label><ToolButton disabled={disabled||testing} onClick={()=>{setBatch(v=>!v);setChecked(new Set())}}>{batch?t("取消"):t("批量测速")}</ToolButton><ToolButton disabled={disabled||testing||nodes.length===0} onClick={()=>onTest(nodes.map(n=>n.id))}>{t("全部测速")}</ToolButton></div>
  <div className="node-tools-bottom"><div className="node-tools-filter">
  <CompactSelect aria-label={t("筛选协议")} value={protocol} onChange={e=>setProtocol(e.target.value)}><option value="">{t("全部协议")}</option>{protocols.map(p=><option key={p} value={p}>{protocolLabel(p)}</option>)}</CompactSelect>
  <CompactSelect aria-label={t("延迟")} value={delay} onChange={e=>setDelay(e.target.value)}>{delayOptions.map(([key,label])=><option key={key} value={key}>{t(label)}{key?" "+nodes.filter(n=>delayCategory(results[n.id])===key).length:""}</option>)}</CompactSelect></div><div className="segmented filter-segments" role="group" aria-label={t("地区")}><button aria-pressed={!region} onClick={()=>setRegion("")}>{t("全部地区")}</button>{groups.map(r=><button key={r.key} aria-pressed={region===r.key} onClick={()=>setRegion(r.key)}>{t(r.label)} {r.count}</button>)}</div><div className="node-tools-actions"><ToolButton disabled={!testing&&!nodes.length} onClick={()=>testing?onCancel():setSort(v=>!v)}>{testing?t("停止测速"):sort?t("默认排序"):t("按延迟排序")}</ToolButton></div></div>
 </div>
 {batch&&<div className="section-head"><ToolButton disabled={testing} onClick={()=>setChecked(new Set(filtered.map(n=>n.id)))}>{t("全选")}</ToolButton><button className="compact" disabled={disabled||testing||![...checked].some(id=>nodes.some(n=>n.id===id))} onClick={()=>onTest([...checked].filter(id=>nodes.some(n=>n.id===id)))}>{t("开始测速")} ({checked.size})</button></div>}
 <div className="card node-list"><button className="node-option auto-node" aria-pressed={selected===0} disabled={disabled||nodes.length===0} onClick={()=>onChoose(0)}><Icon name="globe"/><span><strong>{t("自动选择")}</strong><small>{t("核心自动测速")}</small></span>{selected===0&&<Icon name="check"/>}</button>
 {filtered.map(n=><div className={"node-row "+(selected===n.id?"selected":"")} key={n.id}>{batch&&<input aria-label={n.name} type="checkbox" checked={checked.has(n.id)} disabled={testing} onChange={e=>setChecked(old=>{const next=new Set(old);if(e.target.checked)next.add(n.id);else next.delete(n.id);return next})}/>}<button className="node-option" aria-pressed={selected===n.id} disabled={disabled} onClick={()=>onChoose(n.id)}><NodeIdentity name={n.name} protocol={protocolLabel(n.protocol)}/></button><button className="node-delay" aria-label={t("测试该节点端到端延迟")+" "+n.name} disabled={disabled||testing} title={results[n.id]?.error??t("测试该节点端到端延迟")} onClick={()=>onTest([n.id])}><DelayBadge value={results[n.id]} pending={pending.has(n.id)}/></button><span className="selected-check">{selected===n.id&&<Icon name="check" size={17}/>}</span></div>)}
 {!filtered.length&&<p className="muted empty-state">{t("没有匹配节点")}</p>}</div>
 </section>;
}
