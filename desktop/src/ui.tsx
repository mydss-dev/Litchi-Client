import {useEffect,useRef,type ReactNode,type ButtonHTMLAttributes,type SelectHTMLAttributes} from "react";
import {t} from "./i18n";
export type IconName="power"|"zap"|"chevron"|"up"|"down"|"search"|"globe"|"user"|"check"|"close"|"refresh"|"wallet"|"leaf"|"sliders"|"receipt"|"message"|"gift"|"lock"|"send"|"logout";
export function Icon({name,size=20}:{name:IconName,size?:number}){
 const paths:Record<typeof name,ReactNode>={power:<><path d="M12 2v10"/><path d="M18.4 5.6a9 9 0 1 1-12.8 0"/></>,zap:<path d="m13 2-9 12h7l-1 8 10-12h-7l1-8Z"/>,chevron:<path d="m9 5 7 7-7 7"/>,up:<path d="m5 15 7-7 7 7"/>,down:<path d="m5 9 7 7 7-7"/>,search:<><circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/></>,globe:<><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></>,user:<><circle cx="12" cy="8" r="4"/><path d="M4 22v-2a8 8 0 0 1 16 0v2"/></>,check:<path d="m5 12 4 4L19 6"/>,close:<path d="m6 6 12 12M6 18 18 6"/>,refresh:<><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5 9a8 8 0 0 1 14-3l1 6M19 15a8 8 0 0 1-14 3l-1-6"/></>,wallet:<><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18M16 15h2"/></>,leaf:<><path d="M20 3C7 2 2 11 7 18c7 5 16-3 13-15Z"/><path d="M4 22 17 7"/></>,sliders:<><path d="M3 6h18M3 12h18M3 18h18"/><circle cx="8" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="9" cy="18" r="2"/></>,
 receipt:<><path d="M5 3h14v18l-3-2-4 2-4-2-3 2zM8 8h8M8 12h8"/></>,
 message:<path d="M21 11a8 8 0 0 1-8 8H5l-3 2 1-5V9a7 7 0 0 1 7-7h3a8 8 0 0 1 8 9Z"/>,
 gift:<><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M5 12v9h14v-9M12 8v13M12 8H8a3 3 0 1 1 3-3l1 3Zm0 0h4a3 3 0 1 0-3-3l-1 3Z"/></>,
 lock:<><rect x="5" y="10" width="14" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3M12 14v3"/></>,
 send:<path d="m3 11 18-8-6 18-4-8-8-2Zm8 2L21 3"/>,
 logout:<><path d="M10 4H5v16h5M9 12h12m-5-5 5 5-5 5"/></>};
 return <svg aria-hidden="true" viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">{paths[name]}</svg>;
}
export function PageHeader({title,subtitle,children,hidden=false,onBack}:{title:string;subtitle?:ReactNode;children?:ReactNode;hidden?:boolean;onBack?:()=>void}){
 return <header className="page-header" hidden={hidden}><div className="page-heading">{onBack&&<button type="button" className="page-back" onClick={onBack} aria-label={t("返回")}><Icon name="chevron" size={18}/></button>}<h1>{title}</h1>{subtitle!==undefined&&<span className="muted">{subtitle}</span>}</div><div className="page-actions">{children}</div></header>
}
export function ToolButton({className="",children,...props}:ButtonHTMLAttributes<HTMLButtonElement>){
 return <button type="button" className={"tool-button secondary "+className} {...props}>{children}</button>
}
export function CompactSelect({className="",children,...props}:SelectHTMLAttributes<HTMLSelectElement>){
 return <select className={"compact-select "+className} {...props}>{children}</select>
}
export function ServiceRow({icon,label,onClick,disabled=false,exit=false}:{icon:IconName;label:string;onClick:()=>void;disabled?:boolean;exit?:boolean}){
 return <button className={"service-row"+(exit?" service-exit":"")} onClick={onClick} disabled={disabled}><Icon name={icon} size={18}/><span>{label}</span>{!exit&&<Icon name="chevron" size={15}/>}</button>
}
export function Segmented<T extends string>({options,value,onChange,disabled=false,label}:{options:readonly {value:T;label:string;disabled?:boolean;title?:string}[];value:T;onChange:(v:T)=>void;disabled?:boolean;label:string}){
 return <div className="segmented" role="group" aria-label={label}>{options.map(o=><button type="button" key={o.value} aria-pressed={value===o.value} disabled={disabled||o.disabled} title={o.title} onClick={()=>onChange(o.value)}>{o.label}</button>)}</div>
}
export function Modal({title,children,busy=false,onClose,error,notice,variant="standard"}:{title:string;children:ReactNode;busy?:boolean;onClose:()=>void;error?:string;notice?:string;variant?:"standard"|"notice"|"purchase"|"payment"|"order"|"ticket-create"|"ticket-chat"|"gift"|"preferences"|"password"|"recharge"|"withdraw"|"transfer"}){
 const ref=useRef<HTMLDialogElement>(null);
 useEffect(()=>{const d=ref.current;if(d&&!d.open)d.showModal();return()=>{if(d?.open)d.close()}},[]);
 return <dialog ref={ref} className={"ui-modal modal-"+variant} aria-label={title} onCancel={e=>{e.preventDefault();if(!busy)onClose()}} onClick={e=>{if(e.target===e.currentTarget&&!busy)onClose()}}>
 <div className="modal-heading"><h2>{title}</h2><button type="button" className="icon-button" disabled={busy} onClick={onClose} aria-label={t("关闭")}><Icon name="close"/></button></div><div className="modal-body">{error&&<p role="alert" className="inline-error">{t(error)}</p>}{notice&&<p role="status" className="commerce-notice">{t(notice)}</p>}{children}</div>
 </dialog>
}
