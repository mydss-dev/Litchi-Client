import {getCurrentWindow} from "@tauri-apps/api/window";
import {currentLocale,t,type LanguagePreference} from "./i18n";
import {Icon} from "./ui";
import {useEffect,useRef,useState,type KeyboardEvent} from "react";
import type {ThemeMode} from "./desktop-settings";
import type {ClientPlatform} from "./platform";

type Choice<T extends string>={value:T;label:string;code?:string};
function QuickMenu<T extends string>({label,face,choices,value,disabled,onChange}:{label:string;face:string;choices:Choice<T>[];value:T;disabled:boolean;onChange:(value:T)=>void}){
 const [open,setOpen]=useState(false);
 const root=useRef<HTMLDivElement>(null),trigger=useRef<HTMLButtonElement>(null);
 useEffect(()=>{
  if(!open)return;
  const outside=(e:PointerEvent)=>{if(!root.current?.contains(e.target as Node))setOpen(false)};
  document.addEventListener("pointerdown",outside);
  return()=>document.removeEventListener("pointerdown",outside);
 },[open]);
 useEffect(()=>{if(disabled)setOpen(false)},[disabled]);
 function close(){setOpen(false);trigger.current?.focus()}
 function menuKeys(e:KeyboardEvent<HTMLDivElement>){
  if(e.key==="Escape"){e.preventDefault();close();return}
  if(!["ArrowDown","ArrowUp","Home","End"].includes(e.key))return;
  const buttons=Array.from(root.current?.querySelectorAll<HTMLButtonElement>('[role=menuitemradio]')??[]);
  if(!buttons.length)return;
  e.preventDefault();const i=buttons.indexOf(document.activeElement as HTMLButtonElement);
  const next=e.key==="Home"?0:e.key==="End"?buttons.length-1:e.key==="ArrowDown"?(i+1)%buttons.length:(i<0?buttons.length-1:(i+buttons.length-1)%buttons.length);
  buttons[next]?.focus();
 }
 return <div ref={root} className="quick-pref" onKeyDown={menuKeys} onBlur={e=>{if(!e.currentTarget.contains(e.relatedTarget))setOpen(false)}}>
  <button ref={trigger} type="button" className="quick-trigger" aria-label={label} aria-haspopup="menu" aria-expanded={open} disabled={disabled} onClick={()=>setOpen(v=>!v)}>{face}<Icon name={open?"up":"down"} size={13}/></button>
  {open&&<div role="menu" aria-label={label} className="quick-menu">{choices.map(c=><button key={c.value} type="button" role="menuitemradio" aria-checked={value===c.value} onClick={()=>{close();if(value!==c.value)onChange(c.value)}}>{c.code&&<small>{c.code}</small>}<span>{c.label}</span>{value===c.value&&<Icon name="check" size={15}/>}</button>)}</div>}
 </div>
}
type Props={platform:Exclude<ClientPlatform,"android">;theme:ThemeMode;language:LanguagePreference;disabled:boolean;onTheme:(theme:ThemeMode)=>void;onLanguage:(language:LanguagePreference)=>void}
export function TitleBar({platform,theme,language,disabled,onTheme,onLanguage}:Props){
 const [error,setError]=useState("");
 const action=(kind:"minimize"|"maximize"|"close")=>{setError("");try{const w=getCurrentWindow();void (kind==="minimize"?w.minimize():kind==="maximize"?w.toggleMaximize():w.close()).catch(e=>setError(String(e)))}catch(e){setError(String(e))}};
 const locale=currentLocale(),code=locale==="zh-CN"?"CN":locale==="zh-TW"?"TW":"EN";
 const languageLabel=locale==="zh-CN"?"简体中文":locale==="zh-TW"?"繁體中文":"English";
 const themeChoices:Choice<ThemeMode>[]=[{value:"system",label:t("跟随系统")},{value:"light",label:t("浅色")},{value:"dark",label:t("深色")}];
 const languageChoices:Choice<LanguagePreference>[]=[{value:"system",label:t("跟随系统")},{value:"zh_CN",label:"简体中文",code:"CN"},{value:"zh_TW",label:"繁體中文",code:"TW"},{value:"en",label:"English",code:"EN"}];
 return <header className={platform==="windows"?"window-titlebar":"mac-preferences-bar"} >
  <div className="window-brand" data-tauri-drag-region={platform==="windows"?true:undefined}><Icon name="leaf" size={18}/><span data-tauri-drag-region={platform==="windows"?true:undefined}>Litchi / {platform==="windows"?"Windows":"macOS"}</span></div>
  {error&&<span className="window-error" role="alert">{error}</span>}
  <div className="quick-prefs">
   <QuickMenu label={t("语言")} face={code+" "+languageLabel} choices={languageChoices} value={language} disabled={disabled} onChange={onLanguage}/>
   <span className="quick-divider" aria-hidden="true"/>
   <QuickMenu label={t("主题")} face={themeChoices.find(c=>c.value===theme)?.label??t("跟随系统")} choices={themeChoices} value={theme} disabled={disabled} onChange={onTheme}/>
  </div>
  {platform==="windows"&&<div className="window-actions">
   <button type="button" aria-label={t("最小化")} onClick={()=>action("minimize")}><svg viewBox="0 0 16 16" aria-hidden="true" width="14" height="14" fill="none" stroke="currentColor"><path d="M3 8h10"/></svg></button>
   <button type="button" aria-label={t("最大化或还原")} onClick={()=>action("maximize")}><svg viewBox="0 0 16 16" aria-hidden="true" width="14" height="14" fill="none" stroke="currentColor"><rect x="4" y="4" width="8" height="8" rx="1"/></svg></button>
   <button className="window-close" type="button" aria-label={t("关闭窗口")} onClick={()=>action("close")}><Icon name="close" size={16}/></button>
  </div>}
 </header>
}
