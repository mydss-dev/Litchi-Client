import {t} from "./i18n";
import {useMemo,useState} from "react";
export type Node={id:number;name:string;protocol:string};
export type DelayResult={id:number;delay_ms:number|null;error:string|null};
const protocolLabel=(p:string)=>({vless:"Vless",vmess:"Vmess",shadowsocks:"Shadowsocks",trojan:"Trojan",hysteria:"Hysteria",hysteria2:"Hysteria2",anytls:"AnyTLS",tuic:"TUIC",socks:"SOCKS",http:"HTTP"} as Record<string,string>)[p.toLowerCase()]??p;
export function NodePicker({nodes,selected,disabled,testing,results,pending,onChoose,onTest,onCancel}:{nodes:Node[];selected:number|null;disabled:boolean;testing:boolean;results:Record<number,DelayResult>;pending:Set<number>;onChoose:(id:number)=>void;onTest:(ids:number[])=>void;onCancel:()=>void}){
 const [search,setSearch]=useState(""),[protocol,setProtocol]=useState(""),[sort,setSort]=useState(false);
 const protocols=useMemo(()=>Array.from(new Set(nodes.map(n=>n.protocol))).sort(),[nodes]);
 const filtered=useMemo(()=>{
  let list=nodes.filter(n=>(!protocol||n.protocol===protocol)&&n.name.toLowerCase().includes(search.trim().toLowerCase()));
  if(sort)list=[...list].sort((a,b)=>(results[a.id]?.delay_ms??Infinity)-(results[b.id]?.delay_ms??Infinity)||a.id-b.id);
  return list;
 },[nodes,protocol,search,sort,results]);
 const delay=(id:number)=>pending.has(id)?t("测速中"):results[id]?.delay_ms!==undefined&&results[id].delay_ms!==null?(results[id].delay_ms===0?"<1 ms":results[id].delay_ms+" ms"):results[id]?t("失败"):t("未测速");
 return <section className="card node-picker">
 <div className="section-head"><h2>{t("节点选择")}</h2><span className="muted">{nodes.length}{t(" 个节点")}</span></div>
 <div className="node-filters"><input aria-label={t("搜索节点")} placeholder={t("搜索节点")} value={search} onChange={e=>setSearch(e.target.value)}/><select aria-label={t("筛选协议")} value={protocol} onChange={e=>setProtocol(e.target.value)}><option value="">{t("全部协议")}</option>{protocols.map(p=><option key={p} value={p}>{protocolLabel(p)}</option>)}</select></div>
 <div className="button-row"><button className="secondary" disabled={disabled||testing||filtered.length===0} onClick={()=>onTest(filtered.map(n=>n.id))}>{search||protocol?t("测速筛选结果"):t("全部测速")}</button><button className="secondary" disabled={!testing&&!nodes.length} onClick={()=>testing?onCancel():setSort(v=>!v)}>{testing?t("停止测速"):sort?t("默认排序"):t("按延迟排序")}</button></div>
 <div className="node-list"><button className="secondary node-option" aria-pressed={selected===0} disabled={disabled||nodes.length===0} onClick={()=>onChoose(0)}><span>{t("自动选择")}</span><small>{t("核心自动测速")}</small></button>
 {filtered.map(n=><div key={n.id} className="node-row"><button className="secondary node-option" aria-pressed={selected===n.id} disabled={disabled} onClick={()=>onChoose(n.id)}><span title={n.name}>{n.name}</span><small>{protocolLabel(n.protocol)}</small></button><button className="secondary node-delay" disabled={disabled||testing} title={results[n.id]?.error??t("测试该节点端到端延迟")} onClick={()=>onTest([n.id])}>{delay(n.id)}</button></div>)}
 {!filtered.length&&<p className="muted">{t("没有匹配节点")}</p>}</div>
 </section>;
}
