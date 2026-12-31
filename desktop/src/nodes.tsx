import {t} from "./i18n";
import {useEffect,useMemo,useState} from "react";
import {Icon,PageHeader,ToolButton} from "./ui";
import {NodeIdentity,regionFor,matchesNodeSearch} from "./region";
export type Node={id:number;name:string;protocol:string;tags?:string[]|null};
export type DelayResult={id:number;delay_ms:number|null;error:string|null};
export function delayCategory(value:DelayResult|undefined,name=""){
 if(!value)return "untested";
 if(value.delay_ms===null)return "failed";
 // Same region-aware scale as the previous client. Unknown regions keep
 // the existing desktop thresholds; zero is a valid sub-ms measurement.
 const zone=regionFor(name)?.zone;
 const [fast,fair]=zone==="asia"?[100,200]:zone==="america"?[200,350]:zone==="europe"?[220,380]:zone==="oceania"?[180,320]:[120,250];
 return value.delay_ms<=fast?"fast":value.delay_ms<=fair?"fair":"slow";
}
function delayLabel(value:DelayResult|undefined,pending=false){
 return pending?t("测速中"):value?.delay_ms!=null?(value.delay_ms===0?"<1 ms":value.delay_ms+" ms"):value?t("失败"):t("未测速");
}
export function DelayBadge({value,name="",pending=false}:{value:DelayResult|undefined;name?:string;pending?:boolean}){
 const category=pending?"untested":delayCategory(value,name);
 const filled=category==="fast"?3:category==="fair"?2:category==="slow"?1:0;
 return <span className={"delay-badge "+category} title={value?.error??undefined}><svg viewBox="0 0 16 16" aria-hidden="true" width="15" height="15" fill="currentColor"><rect opacity={filled>=1?1:.25} x="1" y="10" width="3" height="5" rx="1"/><rect opacity={filled>=2?1:.25} x="6" y="6" width="3" height="9" rx="1"/><rect opacity={filled>=3?1:.25} x="11" y="2" width="3" height="13" rx="1"/></svg>{delayLabel(value,pending)}</span>
}
export function NodePicker({nodes,selected,disabled,testing,results,pending,onChoose,onTest,onCancel,onRefresh,refreshDisabled=disabled}:{nodes:Node[];selected:number|null;disabled:boolean;testing:boolean;results:Record<number,DelayResult>;pending:Set<number>;onChoose:(id:number)=>void;onTest:(ids:number[])=>void;onCancel:()=>void;onRefresh?:()=>void;refreshDisabled?:boolean}){
 const [search,setSearch]=useState(""),[sort,setSort]=useState(false),[region,setRegion]=useState("");
 const groups=useMemo(()=>{const map=new Map<string,{key:string;label:string;count:number}>();for(const n of nodes){const r=regionFor(n.name);const key=r?.key??"other";const a=map.get(key);map.set(key,{key,label:r?.label??"其他",count:(a?.count??0)+1})}return [...map.values()]},[nodes]);
 const activeRegion=groups.some(g=>g.key===region)?region:"";
 useEffect(()=>{if(region&&!activeRegion)setRegion("")},[region,activeRegion]);
 const filtered=useMemo(()=>{let list=nodes.filter(n=>(!activeRegion||(regionFor(n.name)?.key??"other")===activeRegion)&&matchesNodeSearch(n.name,n.tags,search));if(sort)list=[...list].sort((a,b)=>(results[a.id]?.delay_ms??Infinity)-(results[b.id]?.delay_ms??Infinity)||a.id-b.id);return list},[nodes,search,sort,activeRegion,results]);
 return <section className="nodes-view">
 <PageHeader title={t("节点")} subtitle={nodes.length+t(" 个节点")}>{onRefresh&&<ToolButton disabled={refreshDisabled||testing} onClick={onRefresh}><Icon name="refresh" size={14}/>{t("刷新节点")}</ToolButton>}<ToolButton disabled={disabled||testing||nodes.length===0} onClick={()=>onTest(nodes.map(n=>n.id))}><Icon name="zap" size={16}/>{t("全部测速")}</ToolButton></PageHeader>
 <div className="node-tools">
  <div className="node-tools-top"><label className="search-field"><Icon name="search" size={16}/><input aria-label={t("搜索节点")} placeholder={t("搜索节点")} value={search} onChange={e=>setSearch(e.target.value)}/></label></div>
  <div className="node-tools-bottom"><div className="segmented filter-segments" role="group" aria-label={t("地区")}><button aria-pressed={!activeRegion} onClick={()=>setRegion("")}>{t("全部地区")}</button>{groups.map(r=><button key={r.key} aria-pressed={activeRegion===r.key} onClick={()=>setRegion(r.key)}>{t(r.label)} {r.count}</button>)}</div><div className="node-tools-actions"><ToolButton disabled={!testing&&!nodes.length} onClick={()=>testing?onCancel():setSort(v=>!v)}>{testing?t("停止测速"):sort?t("默认排序"):t("按延迟排序")}</ToolButton></div></div>
 </div>
 <div className="node-list"><button className="node-option auto-node" aria-pressed={selected===0} disabled={disabled||nodes.length===0} onClick={()=>onChoose(0)}><Icon name="globe"/><span><strong>{t("自动选择")}</strong><small>{t("核心自动测速")}</small></span>{selected===0&&<Icon name="check"/>}</button>
 {filtered.map(n=><div className={"node-row "+(selected===n.id?"selected":"")} key={n.id}><button className="node-option" aria-pressed={selected===n.id} disabled={disabled} onClick={()=>onChoose(n.id)}><NodeIdentity name={n.name} tags={n.tags}/></button><button className="node-delay" aria-busy={pending.has(n.id)} aria-label={t("测试该节点端到端延迟")+" "+n.name} disabled={disabled||testing} title={results[n.id]?.error??t("测试该节点端到端延迟")} onClick={()=>onTest([n.id])}><Icon name="zap" size={18}/>{(pending.has(n.id)||results[n.id])&&<span className={"node-probe-result "+(pending.has(n.id)?"untested":delayCategory(results[n.id],n.name))}>{delayLabel(results[n.id],pending.has(n.id))}</span>}</button><span className="selected-check">{selected===n.id&&<Icon name="check" size={17}/>}</span></div>)}
 {!filtered.length&&<p className="muted empty-state">{t("没有匹配节点")}</p>}</div>
 </section>;
}
