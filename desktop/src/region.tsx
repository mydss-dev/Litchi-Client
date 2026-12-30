import {t} from "./i18n";
import hk from "./assets/hk-flag.png";import jp from "./assets/jp-flag.png";import us from "./assets/us-flag.png";import sg from "./assets/sg-flag.png";import ph from "./assets/ph-flag.png";
import {Icon} from "./ui";
const regions=[
 {key:"hk",label:"香港",english:"Hong Kong",flag:hk,pattern:/香港|hong\s*kong|\bHK\b|\u{1F1ED}\u{1F1F0}/iu},
 {key:"jp",label:"日本",english:"Japan",flag:jp,pattern:/日本|japan|东京|東京|\bJP\b|\u{1F1EF}\u{1F1F5}/iu},
 {key:"us",label:"美国",english:"United States",flag:us,pattern:/美国|美國|united states|\bUS\b|\u{1F1FA}\u{1F1F8}/iu},
 {key:"sg",label:"新加坡",english:"Singapore",flag:sg,pattern:/新加坡|singapore|\bSG\b|\u{1F1F8}\u{1F1EC}/iu},
 {key:"ph",label:"菲律宾",english:"Philippines",flag:ph,pattern:/菲律宾|菲律賓|philippin|\bPH\b|\u{1F1F5}\u{1F1ED}/iu}
] as const;
export function regionFor(name:string){return regions.find(r=>r.pattern.test(name));}
export function Flag({name}:{name:string}){const r=regionFor(name);return r?<img className="node-flag" src={r.flag} alt={t(r.label)}/>:<span className="node-flag flag-neutral"><Icon name="globe" size={24}/></span>}
export function NodeIdentity({name,tags}:{name:string;tags?:string[]|null}){const region=regionFor(name);return <div className="node-identity"><Flag name={name}/><div className="node-name"><strong title={name}>{name}</strong>{region&&<small>{region.english}</small>}</div>{!!tags?.length&&<span className="node-tags" title={tags.join(" · ")}>{tags.slice(0,2).map(tag=><span className="node-tag" key={tag}>{tag}</span>)}{tags.length>2&&<span className="node-tag">+{tags.length-2}</span>}</span>}</div>}
