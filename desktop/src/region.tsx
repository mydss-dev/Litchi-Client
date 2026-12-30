import {t} from "./i18n";
import hk from "./assets/hk-flag.png";import jp from "./assets/jp-flag.png";import us from "./assets/us-flag.png";import sg from "./assets/sg-flag.png";import ph from "./assets/ph-flag.png";
import {Icon} from "./ui";
type Zone="asia"|"america"|"europe"|"oceania"|"other";
type Region={key:string;label:string;english:string;zone:Zone;aliases:readonly string[];flag:string};
const importedFlags=import.meta.glob<string>("./assets/flags/*.svg",{eager:true,query:"?url",import:"default"});
const originalFlags:Record<string,string>={hk,jp,us,sg,ph};
const definitions:readonly [string,string,string,Zone,readonly string[]][]=[
 ["hk","香港","Hong Kong","asia",["香港","hong kong","hongkong"]],
 ["jp","日本","Japan","asia",["日本","japan","东京","東京","tokyo","大阪","osaka"]],
 ["us","美国","United States","america",["美国","美國","united states","usa","los angeles","new york","chicago","san francisco"]],
 ["sg","新加坡","Singapore","asia",["新加坡","singapore"]],
 ["ph","菲律宾","Philippines","asia",["菲律宾","菲律賓","philippines","manila"]],
 ["tw","台湾","Taiwan","asia",["台湾","台灣","臺灣","taiwan","taipei","台北","臺北"]],
 ["kr","韩国","South Korea","asia",["韩国","韓國","south korea","korea","seoul","首尔","首爾"]],
 ["gb","英国","United Kingdom","europe",["英国","英國","united kingdom","britain","london","伦敦","倫敦"]],
 ["de","德国","Germany","europe",["德国","德國","germany","frankfurt","berlin","法兰克福","法蘭克福"]],
 ["fr","法国","France","europe",["法国","法國","france","paris","巴黎"]],
 ["nl","荷兰","Netherlands","europe",["荷兰","荷蘭","netherlands","amsterdam","阿姆斯特丹"]],
 ["au","澳大利亚","Australia","oceania",["澳大利亚","澳大利亞","澳洲","australia","sydney","melbourne","悉尼"]],
 ["ca","加拿大","Canada","america",["加拿大","canada","toronto","vancouver"]],
 ["in","印度","India","asia",["印度","india","mumbai","孟买","孟買"]],
 ["br","巴西","Brazil","america",["巴西","brazil"]],
 ["ru","俄罗斯","Russia","europe",["俄罗斯","俄羅斯","russia","moscow","莫斯科"]],
 ["tr","土耳其","Türkiye","europe",["土耳其","turkey","türkiye","istanbul"]],
 ["vn","越南","Vietnam","asia",["越南","vietnam"]],
 ["th","泰国","Thailand","asia",["泰国","泰國","thailand","bangkok","曼谷"]],
 ["my","马来西亚","Malaysia","asia",["马来西亚","馬來西亞","malaysia","kuala lumpur","吉隆坡"]],
 ["id","印度尼西亚","Indonesia","asia",["印度尼西亚","印度尼西亞","印尼","indonesia","jakarta"]],
 ["mx","墨西哥","Mexico","america",["墨西哥","mexico"]],
 ["es","西班牙","Spain","europe",["西班牙","spain","madrid"]],
 ["it","意大利","Italy","europe",["意大利","義大利","italy","milan","rome"]],
 ["nz","新西兰","New Zealand","oceania",["新西兰","新西蘭","紐西蘭","new zealand"]],
 ["za","南非","South Africa","other",["南非","south africa"]],
 ["ae","阿联酋","United Arab Emirates","asia",["阿联酋","阿聯酋","united arab emirates","dubai","迪拜"]],
];
const regions:Region[]=definitions.map(([key,label,english,zone,aliases])=>({key,label,english,zone,aliases,flag:originalFlags[key]??importedFlags["./assets/flags/"+key+".svg"]}));
const emoji=(key:string)=>String.fromCodePoint(...key.toUpperCase().split("").map(c=>0x1f1e6+c.charCodeAt(0)-65));
const token=(name:string,code:string)=>new RegExp("(?:^|[^a-z])"+code+"(?=$|[^a-z])","i").test(name);
export function regionFor(name:string){
 const normalized=name.toLowerCase();
 // Meaningful names win over short prefixes (e.g. "HK-台湾01"). If a
 // name genuinely describes multiple countries, do not guess its exit.
 const matches=regions.flatMap(r=>r.aliases.filter(a=>/[a-z]/i.test(a)?token(normalized,a):normalized.includes(a)).map(alias=>({r,alias})));
 const named=[...new Set(matches.filter(m=>!matches.some(other=>other.r!==m.r&&other.alias.length>m.alias.length&&other.alias.includes(m.alias))).map(m=>m.r))];
 if(named.length===1)return named[0];
 if(named.length>1)return undefined;
 const flags=regions.filter(r=>name.includes(emoji(r.key)));
 if(flags.length===1)return flags[0];
 if(flags.length>1)return undefined;
 const coded=regions.filter(r=>token(normalized,r.key)||(r.key==="gb"&&token(normalized,"uk")));
 return coded.length===1?coded[0]:undefined;
}
export function regionLabel(region:Region){return t(region.label)}
export function matchesNodeSearch(name:string,tags:readonly string[]|null|undefined,query:string){
 const q=query.trim().toLowerCase();if(!q)return true;
 const r=regionFor(name);
 return [name,...(tags??[]),...(r?[r.key,r.english,r.label,regionLabel(r),...r.aliases]:[])].some(v=>v.toLowerCase().includes(q));
}
export function Flag({name}:{name:string}){const r=regionFor(name);return r?.flag?<img className="node-flag" src={r.flag} alt={regionLabel(r)}/>:<span className="node-flag flag-neutral"><Icon name="globe" size={24}/></span>}
export function NodeIdentity({name,tags}:{name:string;tags?:string[]|null}){const region=regionFor(name);return <div className="node-identity"><Flag name={name}/><div className="node-name"><strong title={name}>{name}</strong>{region&&<small>{region.english}</small>}</div>{!!tags?.length&&<span className="node-tags" title={tags.join(" · ")}>{tags.slice(0,2).map(tag=><span className="node-tag" key={tag}>{tag}</span>)}{tags.length>2&&<span className="node-tag">+{tags.length-2}</span>}</span>}</div>}
