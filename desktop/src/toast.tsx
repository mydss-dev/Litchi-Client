import {useEffect,useLayoutEffect,useRef,useState,useSyncExternalStore} from "react";
import {createPortal} from "react-dom";
import {t,useLocale} from "./i18n";
import {Icon} from "./ui";
import "./toast.css";

export type ToastType="success"|"error"|"warning"|"info";
type Toast={message:string;type:ToastType};
let current:Toast|null=null;
let timer:number|undefined;
const subscribers=new Set<()=>void>();
const snapshot=()=>current;
const subscribe=(fn:()=>void)=>{subscribers.add(fn);return()=>{subscribers.delete(fn)}};
function publish(toast:Toast|null){current=toast;subscribers.forEach(fn=>fn())}
function stopTimer(){if(timer!==undefined){window.clearTimeout(timer);timer=undefined}}
export function dismissToast(){stopTimer();if(current!==null)publish(null)}
export function showToast(message:string,type:ToastType="info"){
 if(!message.trim())return;
 stopTimer();
 const next={message,type};
 publish(next);
 timer=window.setTimeout(()=>{if(current===next)dismissToast()},type==="error"?4000:2500);
}

function activeTarget():HTMLElement {
 const dialogs=document.querySelectorAll<HTMLDialogElement>("dialog[open]");
 return dialogs.item(dialogs.length-1)??document.body;
}

export function ToastHost(){
 const toast=useSyncExternalStore(subscribe,snapshot,snapshot);
 useLocale();
 const [target,setTarget]=useState(activeTarget);
 const element=useRef<HTMLDivElement>(null);
 useLayoutEffect(()=>{
  if(!toast)return;
  const update=()=>setTarget(activeTarget());
  update();
  const observer=new MutationObserver(update);
  observer.observe(document.body,{subtree:true,childList:true,attributes:true,attributeFilter:["open"]});
  return()=>observer.disconnect();
 },[toast]);
 useEffect(()=>{
  const node=element.current;
  if(!node||typeof node.showPopover!=="function")return;
  // A dialog can unmount between portal render and this passive effect.
  // Reparent to the live top layer instead of throwing and unmounting React.
  if(!node.isConnected){setTarget(activeTarget());return;}
  if(!node.matches(":popover-open"))node.showPopover();
  return()=>{if(node.isConnected&&node.matches(":popover-open"))node.hidePopover()};
 },[target,toast]);
 if(!toast)return null;
 return createPortal(<div ref={element} popover="manual" className={"global-toast "+toast.type} role={toast.type==="error"?"alert":"status"} aria-atomic="true">
  <span className="global-toast-icon" aria-hidden="true">{toast.type==="success"?<Icon name="check" size={20}/>:toast.type==="error"?<Icon name="close" size={20}/>:<span>{toast.type==="warning"?"!":"i"}</span>}</span>
  <span className="global-toast-message">{t(toast.message)}</span>
  <button className="global-toast-dismiss" type="button" aria-label={t("关闭通知")} onClick={dismissToast}><Icon name="close" size={16}/></button>
 </div>,target);
}
