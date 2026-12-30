import {useEffect,useRef,type ReactNode} from "react";
import {t} from "./i18n";
export function Icon({name,size=20}:{name:"power"|"chevron"|"up"|"down"|"search"|"globe"|"user"|"check"|"close"|"refresh"|"wallet"|"leaf"|"sliders",size?:number}){
 const paths:Record<typeof name,ReactNode>={power:<><path d="M12 2v10"/><path d="M18.4 5.6a9 9 0 1 1-12.8 0"/></>,chevron:<path d="m9 5 7 7-7 7"/>,up:<path d="m5 15 7-7 7 7"/>,down:<path d="m5 9 7 7 7-7"/>,search:<><circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/></>,globe:<><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></>,user:<><circle cx="12" cy="8" r="4"/><path d="M4 22v-2a8 8 0 0 1 16 0v2"/></>,check:<path d="m5 12 4 4L19 6"/>,close:<path d="m6 6 12 12M6 18 18 6"/>,refresh:<><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5 9a8 8 0 0 1 14-3l1 6M19 15a8 8 0 0 1-14 3l-1-6"/></>,wallet:<><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18M16 15h2"/></>,leaf:<><path d="M20 3C7 2 2 11 7 18c7 5 16-3 13-15Z"/><path d="M4 22 17 7"/></>,sliders:<><path d="M3 6h18M3 12h18M3 18h18"/><circle cx="8" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="9" cy="18" r="2"/></>};
 return <svg aria-hidden="true" viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">{paths[name]}</svg>;
}
export function Segmented<T extends string>({options,value,onChange,disabled=false,label}:{options:readonly {value:T;label:string;disabled?:boolean;title?:string}[];value:T;onChange:(v:T)=>void;disabled?:boolean;label:string}){
 return <div className="segmented" role="group" aria-label={label}>{options.map(o=><button type="button" key={o.value} aria-pressed={value===o.value} disabled={disabled||o.disabled} title={o.title} onClick={()=>onChange(o.value)}>{o.label}</button>)}</div>
}
export function Modal({title,children,busy=false,onClose,error,notice}:{title:string;children:ReactNode;busy?:boolean;onClose:()=>void;error?:string;notice?:string}){
 const ref=useRef<HTMLDialogElement>(null);
 useEffect(()=>{const d=ref.current;if(d&&!d.open)d.showModal();return()=>{if(d?.open)d.close()}},[]);
 return <dialog ref={ref} className="ui-modal" aria-label={title} onCancel={e=>{e.preventDefault();if(!busy)onClose()}} onClick={e=>{if(e.target===e.currentTarget&&!busy)onClose()}}>
 <div className="modal-heading"><h2>{title}</h2><button type="button" className="icon-button" disabled={busy} onClick={onClose} aria-label={t("关闭")}><Icon name="close"/></button></div><div className="modal-body">{error&&<p role="alert" className="inline-error">{t(error)}</p>}{notice&&<p role="status" className="commerce-notice">{t(notice)}</p>}{children}</div>
 </dialog>
}
