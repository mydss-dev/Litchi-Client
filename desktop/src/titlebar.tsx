import {getCurrentWindow} from "@tauri-apps/api/window";
import {t} from "./i18n";
import {Icon} from "./ui";
import {useState} from "react";
export function TitleBar(){
 const [error,setError]=useState("");
 const action=(kind:"minimize"|"maximize"|"close")=>{setError("");try{const w=getCurrentWindow();void (kind==="minimize"?w.minimize():kind==="maximize"?w.toggleMaximize():w.close()).catch(e=>setError(String(e)))}catch(e){setError(String(e))}};
 return <header className="window-titlebar" data-tauri-drag-region>
  <div className="window-brand" data-tauri-drag-region><Icon name="leaf" size={18}/><span data-tauri-drag-region>Litchi / Windows</span></div>
  {error&&<span className="window-error" role="alert">{error}</span>}
  <div className="window-actions">
   <button type="button" aria-label={t("最小化")} onClick={()=>action("minimize")}><svg viewBox="0 0 16 16" aria-hidden="true" width="14" height="14" fill="none" stroke="currentColor"><path d="M3 8h10"/></svg></button>
   <button type="button" aria-label={t("最大化或还原")} onClick={()=>action("maximize")}><svg viewBox="0 0 16 16" aria-hidden="true" width="14" height="14" fill="none" stroke="currentColor"><rect x="4" y="4" width="8" height="8" rx="1"/></svg></button>
   <button className="window-close" type="button" aria-label={t("关闭窗口")} onClick={()=>action("close")}><Icon name="close" size={16}/></button>
  </div>
 </header>
}
