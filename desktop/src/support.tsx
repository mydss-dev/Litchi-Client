import {Icon,Modal,PageHeader,ToolButton,Segmented} from "./ui";
import {t,currentLocale} from "./i18n";
import {createElement,useCallback,useEffect,useMemo,useRef,useState,type ReactNode} from "react";
import {invoke} from "@tauri-apps/api/core";
import {date} from "./account";
import {showToast} from "./toast";

type Message={id:number;is_me:boolean;message:string;images:string[];linked_images:string[];created_at:number};
type Ticket={id:number;subject:string;level:number;status:number;reply_status:number;message:Message[]|null;updated_at:number};
type Notice={id:number;title:string;content:string;img_url:string|null;created_at:number;tags:string[]};
type NoticePage={data:Notice[];total:number};
const ticketPath=(s:string)=>/^\/uploads\/ticket\/[a-f0-9]{32}\.(?:png|jpe?g|gif|webp)$/i.test(s);
function safeHttps(raw:string){try{const u=new URL(raw);return u.protocol==="https:"&&!u.username&&!u.password?u.href:null;}catch{return null;}}
function ExternalLink({url,children}:{url:string;children:ReactNode}){
  const valid=safeHttps(url),[error,setError]=useState("");
  if(!valid)return <span>{children}</span>;
  return <><button className="text-link" type="button" onClick={()=>{setError("");void invoke("open_support_link",{url:valid}).catch(e=>setError(String(e)));}}>{children}</button>{error&&<span role="alert" className="inline-error">{t(error)}</span>}</>;
}
const allowedTags=new Set(["p","div","span","ul","ol","li","strong","b","em","i","u","br","h1","h2","h3","h4","blockquote","hr","pre","code","a","img","table","thead","tbody","tr","td","th"]);
const omittedTags=new Set(["script","style","iframe","object","embed","svg","math","form","input","button","textarea","video","audio","link","meta","base"]);
function inlineText(text:string):ReactNode[]{
  const pattern=/\[([^\]]+)\]\((https:\/\/[^)]+)\)/g;
  const output:ReactNode[]=[];let end=0;
  for(const match of text.matchAll(pattern)){const start=match.index??0;output.push(text.slice(end,start),<ExternalLink key={start} url={match[2]}>{match[1]}</ExternalLink>);end=start+match[0].length;}
  output.push(text.slice(end));return output;
}
function htmlNode(node:Node,key:string):ReactNode{
  if(node.nodeType===Node.TEXT_NODE)return node.textContent;
  if(!(node instanceof Element))return null;
  const tag=node.tagName.toLowerCase();
  if(omittedTags.has(tag))return null;
  const children=Array.from(node.childNodes).map((child,i)=>htmlNode(child,key+"-"+i));
  if(!allowedTags.has(tag))return children;
  if(tag==="a")return <ExternalLink key={key} url={node.getAttribute("href")??""}>{children}</ExternalLink>;
  if(tag==="img"){const src=node.getAttribute("src")??"";return <ExternalLink key={key} url={src}>{node.getAttribute("alt")||t("查看图片")}</ExternalLink>;}
  return createElement(/^h[1-4]$/.test(tag)?"h3":tag,{key},...children);
}
function RichText({content}:{content:string}){
  const nodes=useMemo(()=>{
    if(!/<[a-z][\s\S]*>/i.test(content))return <div className="plain-content">{inlineText(content)}</div>;
    // Template contents remain inert. Only allowlisted React nodes are created;
    // no raw HTML, event attributes, auto-loaded remote scripts or iframes.
    const template=document.createElement("template");template.innerHTML=content;
    return Array.from(template.content.childNodes).map((node,i)=>htmlNode(node,String(i)));
  },[content]);
  return <div className="rich-content">{nodes}</div>;
}
function NoticeContent({notice}:{notice:Notice}){
  return <><h3>{notice.title}</h3><time className="muted">{date(notice.created_at)}</time><RichText content={notice.content}/>
    {notice.img_url&&<ExternalLink url={notice.img_url}>{t("查看公告图片")}</ExternalLink>}</>;
}
type HomeUpdate={version:string;busy:boolean;content:ReactNode};
export function HomeNotice({visible,update}:{visible:boolean;update?:HomeUpdate}){
 const [notices,setNotices]=useState<Notice[]>([]),[dismiss,setDismiss]=useState<Set<number>>(new Set()),[current,setCurrent]=useState(""),[opened,setOpened]=useState<{key:string;notice:Notice|null}|null>(null);
 const [hovered,setHovered]=useState(false),[focused,setFocused]=useState(false),[error,setError]=useState(""),[retry,setRetry]=useState(0),[notificationOpen,setNotificationOpen]=useState(false);
 const notificationRef=useRef<HTMLDivElement>(null),notificationButton=useRef<HTMLButtonElement>(null);
 useEffect(()=>{if(!notificationOpen)return;const outside=(e:PointerEvent)=>{if(!notificationRef.current?.contains(e.target as Node))setNotificationOpen(false)};document.addEventListener("pointerdown",outside);return()=>document.removeEventListener("pointerdown",outside)},[notificationOpen]);
 const updateKey=update?"update:"+update.version:"";
 const entries=useMemo(()=>[...(updateKey?[{key:updateKey,notice:null}]:[]),...notices.filter(n=>!dismiss.has(n.id)).map(n=>({key:"notice:"+n.id,notice:n}))],[updateKey,notices,dismiss]);
 // When a newly available update arrives, it owns the first position. In a
 // later refresh retain the shown entry by identity rather than array index.
 useEffect(()=>{if(updateKey)setCurrent(updateKey)},[updateKey]);
 useEffect(()=>{if(update?.busy&&updateKey)setCurrent(updateKey)},[update?.busy,updateKey]);
 useEffect(()=>{if(!visible)return;let active=true;setError("");
   invoke<NoticePage>("notices",{page:1}).then(data=>{if(active){setNotices(data.data);setError("")}}).catch(e=>{if(active)setError(String(e))});
   return()=>{active=false};
 },[visible,retry]);
 useEffect(()=>{if(!visible){setHovered(false);setFocused(false);setOpened(null);setNotificationOpen(false)}},[visible]);
 const index=Math.max(0,entries.findIndex(e=>e.key===current)),entry=entries[index];
 const step=useCallback((delta:number)=>setCurrent(old=>{
   if(entries.length<2)return old;
   const i=Math.max(0,entries.findIndex(e=>e.key===old));return entries[(i+delta+entries.length)%entries.length].key;
 }),[entries]);
 useEffect(()=>{if(!visible||entries.length<2||hovered||focused||opened||notificationOpen||update?.busy)return;
   const timer=window.setTimeout(()=>step(1),8000);return()=>clearTimeout(timer);
 },[visible,entries,current,hovered,focused,opened,notificationOpen,update?.busy,step]);
 if(!visible)return null;
 if(!entry&&!notices.length)return error?<div className="home-banner warning-note" role="status">{t("公告读取失败")}<span title={error} className="muted">{t("请稍后重试")}</span><button className="text-link" onClick={()=>setRetry(v=>v+1)}>{t("重试")}</button></div>:null;
 const isUpdate=!!entry&&entry.notice===null;
 const updateTitle=update?.busy?t("正在下载并校验…"):t("新版本可用")+" · "+update?.version;
 return <><div className="home-banner home-announcement notice-lane" onMouseEnter={()=>setHovered(true)} onMouseLeave={()=>setHovered(false)} onFocusCapture={()=>setFocused(true)} onBlurCapture={e=>{if(!e.currentTarget.contains(e.relatedTarget))setFocused(false)}} aria-label={t("公告")}>
   {entry&&(isUpdate?<Icon name="refresh" size={16}/>:<svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round"><path d="M4 10h5l9-5v14l-9-5H4zM9 14l2 6"/></svg>)}
   <strong title={isUpdate?updateTitle:entry?.notice?.title}>{entry?(isUpdate?updateTitle:entry.notice?.title):t("公告")}</strong>
   {entry&&<button className="text-link" onClick={()=>setOpened(entry)}>{t("查看详情")} ›</button>}
   {entries.length>1&&<div className="notice-pager"><button className="icon-button notice-prev" aria-label={t("上一页")} disabled={update?.busy} onClick={()=>step(-1)}><Icon name="chevron" size={14}/></button><span className="muted">{index+1}/{entries.length}</span><button className="icon-button" aria-label={t("下一页")} disabled={update?.busy} onClick={()=>step(1)}><Icon name="chevron" size={14}/></button></div>}
   {notices.length>0&&<div ref={notificationRef} className="notice-dropdown" onKeyDown={e=>{if(e.key==="Escape"){e.preventDefault();setNotificationOpen(false);notificationButton.current?.focus()}}}>
    <button ref={notificationButton} type="button" className="notice-trigger" aria-label={t("通知")} aria-expanded={notificationOpen} onClick={()=>setNotificationOpen(v=>!v)}><svg viewBox="0 0 24 24" aria-hidden="true" width="15" height="15" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round"><path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9Z M10 21h4"/></svg>{t("通知")}<Icon name={notificationOpen?"up":"down"} size={13}/></button>
    {notificationOpen&&<div className="notice-dropdown-panel"><strong>{t("公告")}</strong>{notices.map(n=><button type="button" key={n.id} onClick={()=>{setNotificationOpen(false);setOpened({key:"notice:"+n.id,notice:n})}}><span>{n.title}</span><small>{date(n.created_at)}</small></button>)}</div>}
   </div>}
   {entry&&!isUpdate&&<button className="icon-button" aria-label={t("关闭公告")} onClick={()=>{if(entry.notice){setDismiss(old=>new Set([...old,entry.notice!.id]));step(1)}}}><Icon name="close" size={14}/></button>}
 </div>{error&&<div className="home-banner warning-note" role="status">{t("公告读取失败")}<button className="text-link" title={error} onClick={()=>setRetry(v=>v+1)}>{t("重试")}</button></div>}
 {opened&&(opened.notice||update)&&<Modal title={t(opened.notice?"公告":"软件更新")} busy={!opened.notice&&!!update?.busy} onClose={()=>setOpened(null)}>{opened.notice?<NoticeContent notice={opened.notice}/>:update?.content}</Modal>}</>;
}
export function LoginNotice(){
   const [notice,setNotice]=useState<Notice|null>(null),[error,setError]=useState(""),[retry,setRetry]=useState(0);
  const dialog=useRef<HTMLDialogElement>(null);
   useEffect(()=>{let live=true;setError("");invoke<Notice|null>("popup_notice").then(n=>{if(live)setNotice(n);}).catch(e=>{if(live)setError(t("登录公告读取失败：")+String(e));});return()=>{live=false};},[retry]);
  useEffect(()=>{if(notice&&dialog.current&&!dialog.current.open)dialog.current.showModal();},[notice]);
   return <>{error&&<div role="status" className="notice">{t(error)} <button className="text-link" onClick={()=>setRetry(v=>v+1)}>{t("重试")}</button></div>}{notice&&<dialog ref={dialog} className="notice-dialog" onClose={()=>setNotice(null)} aria-label={t("登录公告")}><NoticeContent notice={notice}/><button onClick={()=>dialog.current?.close()}>{t("关闭")}</button></dialog>}</>;
}
function Attachment({path}:{path:string}){
  const [src,setSrc]=useState<string|null>(null),[error,setError]=useState(""),[rev,setRev]=useState(0);
  const dialog=useRef<HTMLDialogElement>(null);
  useEffect(()=>{if(!ticketPath(path))return;let live=true;setSrc(null);setError("");invoke<string>("ticket_image",{path}).then(result=>{if(live)setSrc(result);}).catch(e=>{if(live)setError(String(e));});return()=>{live=false};},[path,rev]);
  if(!ticketPath(path))return <ExternalLink url={path}>{t("查看外链图片")}</ExternalLink>;
  if(error)return <button className="secondary" title={t(error)} onClick={()=>setRev(v=>v+1)}>{t("图片加载失败，重试")}</button>;
  if(!src)return <span className="attachment-placeholder" role="status">{t("加载图片…")}</span>;
  return <><button type="button" className="attachment" onClick={()=>dialog.current?.showModal()} aria-label={t("查看工单图片")}><img src={src} alt={t("工单附件")}/></button>
    <dialog ref={dialog} className="notice-dialog attachment-dialog" aria-label={t("工单图片")}><img src={src} alt={t("工单附件原图")}/><button className="secondary" onClick={()=>dialog.current?.close()}>{t("关闭")}</button></dialog></>;
}
const ticketStatus=(ticket:Ticket)=>ticket.status===1?t("已关闭"):ticket.reply_status===1?t("已回复"):t("待回复");
const levelName=(level:number)=>[t("低级"),t("中级"),t("高级")][level]??t("未知");
function toEncoded(file:File):Promise<string>{return new Promise((resolve,reject)=>{
  const reader=new FileReader();reader.onload=()=>{const text=String(reader.result);const comma=text.indexOf(",");if(comma<0)reject(new Error(t("图片读取失败")));else resolve(text.slice(comma+1));};reader.onerror=()=>reject(new Error(t("图片读取失败")));reader.readAsDataURL(file);
});}
function AttachmentsEditor({enabled,images,setImages,busy,upload}:{enabled:boolean;images:string[];setImages:(v:string[])=>void;busy:boolean;upload:(file:File)=>Promise<void>}){
  return <>{images.length>0&&<div className="attachments">{images.map(path=><div key={path} className="attachment-edit"><Attachment path={path}/><button className="secondary compact" disabled={busy} type="button" onClick={()=>setImages(images.filter(i=>i!==path))}>{t("移除")}</button></div>)}</div>}
    {enabled&&<label>{t("添加图片（最多5张）")}<input type="file" accept="image/png,image/jpeg,image/gif,image/webp" disabled={busy||images.length>=5} onChange={e=>{const file=e.currentTarget.files?.[0];e.currentTarget.value="";if(file)void upload(file);}}/></label>}</>;
}
function Tickets({visible,onBusy}:{visible:boolean;onBusy:(v:boolean)=>void}){
  const [ticketQuery,setTicketQuery]=useState(""),[ticketFilter,setTicketFilter]=useState("all"),[priorityFilter,setPriorityFilter]=useState("");
   const [tickets,setTickets]=useState<Ticket[]|null>(null),[enabled,setEnabled]=useState<boolean|null>(null),[selected,setSelected]=useState<number|null>(null),[detail,setDetail]=useState<Ticket|null>(null);
  const [busy,setBusy]=useState(false),[loading,setLoading]=useState(false),[error,setError]=useState("");
  const [showTicket,setShowTicket]=useState(false),[creating,setCreating]=useState(false),[subject,setSubject]=useState(""),[priority,setPriority]=useState(1),[body,setBody]=useState(""),[images,setImages]=useState<string[]>([]);
  const [reply,setReply]=useState(""),[replyImages,setReplyImages]=useState<string[]>([]),[closing,setClosing]=useState(false);
  const [uncertainReplies,setUncertainReplies]=useState<Set<number>>(new Set());
  const openedTicket=useRef<number|null>(null);
   const [listError,setListError]=useState(""),[configError,setConfigError]=useState(""),[detailError,setDetailError]=useState(""),[configLoading,setConfigLoading]=useState(false);
   const action=useRef(false),revision=useRef(0),detailRevision=useRef(0),configRevision=useRef(0),readingList=useRef(false);
   const readConfig=useCallback(async()=>{
     const request=++configRevision.current;setConfigLoading(true);setEnabled(null);setConfigError("");
     try{const allow=await invoke<boolean>("ticket_image_enabled");if(request===configRevision.current)setEnabled(allow)}
     catch(e){if(request===configRevision.current)setConfigError(String(e))}
     finally{if(request===configRevision.current)setConfigLoading(false)}
   },[]);
   const load=useCallback(async(background=false):Promise<Ticket[]|null>=>{
     if(background&&readingList.current)return null;
     const request=++revision.current;readingList.current=true;if(!background)setLoading(true);
     // Settings availability and timeouts do not block the ticket list or
     // text-only submissions. Poll only tickets, not static configuration.
     if(!background)void readConfig();
     const rows=invoke<Ticket[]>("tickets").then(rows=>{
       if(request!==revision.current)return null;
       const sorted=[...rows].sort((a,b)=>b.updated_at-a.updated_at);setTickets(sorted);setListError("");setSelected(old=>openedTicket.current??(old&&sorted.some(t=>t.id===old)?old:sorted[0]?.id??null));return sorted;
     }).catch(e=>{if(request===revision.current){setTickets(null);setListError(t("读取工单失败：")+String(e))}return null});
     const result=await rows;if(request===revision.current){readingList.current=false;setLoading(false)}return result;
   },[readConfig]);
   const refreshDetail=useCallback(async(id:number)=>{
     const request=++detailRevision.current;
     try{const value=await invoke<Ticket>("ticket_detail",{id});if(request===detailRevision.current){setDetail(value);setDetailError("");setTickets(old=>old?.map(row=>row.id===id?{...row,status:value.status,reply_status:value.reply_status,updated_at:value.updated_at}:row).sort((a,b)=>b.updated_at-a.updated_at)??null)}}
     catch(e){if(request===detailRevision.current){setDetail(null);setDetailError(t("读取会话失败：")+String(e))}}
   },[]);
   useEffect(()=>{if(!visible)return;setError("");void load();const timer=window.setInterval(()=>{if(!action.current)void load(true)},15000);return()=>{revision.current++;configRevision.current++;readingList.current=false;clearInterval(timer)}},[visible,load]);
  useEffect(()=>{
    if(!visible||selected===null)return;
     const id=selected;
     let alive=true,reading=false;
    async function refresh(){
      if(reading||action.current)return;reading=true;
       try{await refreshDetail(id);}
      finally{reading=false;}
    }
     // Selection changes (including a freshly created ticket) always get an
     // initial detail read, even while the create operation is finishing.
     setDetailError("");void refreshDetail(id);const timer=window.setInterval(()=>{if(alive)void refresh()},15000);return()=>{alive=false;detailRevision.current++;clearInterval(timer)};
   },[visible,selected,refreshDetail]);
  const active=detail?.id===selected?detail:null;
  const ticketPresent=selected!==null&&tickets?.some(t=>t.id===selected)===true;
  const replyUncertain=selected!==null&&uncertainReplies.has(selected);
  const filteredTickets=tickets?.filter(t=>(ticketFilter==="all"||ticketFilter==="open"&&t.status!==1||ticketFilter==="closed"&&t.status===1)&&(!priorityFilter||t.level===Number(priorityFilter))&&t.subject.toLowerCase().includes(ticketQuery.trim().toLowerCase()));
  const hasOpen=tickets?.some(t=>t.status===0)??true;
   async function run(op:()=>Promise<void>){if(action.current)return;action.current=true;revision.current++;detailRevision.current++;readingList.current=false;setLoading(false);setBusy(true);onBusy(true);setError("");try{await op();}catch(e){setError(String(e));showToast(String(e),"error");}finally{action.current=false;setBusy(false);onBusy(false);}}
  async function upload(file:File,compose:"new"|"reply"){
    await run(async()=>{
      if(!["image/png","image/jpeg","image/gif","image/webp"].includes(file.type)||file.size<1||file.size>5*1024*1024)throw new Error(t("仅支持5 MB以内的PNG、JPEG、GIF、WebP"));
      const result=await invoke<{url:string;size:number}>("upload_ticket_image",{encoded:await toEncoded(file)});
      const existing=compose==="new"?images:replyImages;
      if(existing.length>=5||!ticketPath(result.url))throw new Error(t("图片响应异常"));
      (compose==="new"?setImages:setReplyImages)(old=>[...old,result.url]);
    });
  }
   async function refreshAll(id=selected){const rows=await load();if(id!==null&&(!rows||rows.some(row=>row.id===id)))await refreshDetail(id);}
  return <section className="ticket-view" hidden={!visible}>
    <section className="support-column">
       <div className="history-tools"><label className="search-field"><Icon name="search" size={16}/><input aria-label={t("搜索工单")} placeholder={t("搜索工单")} value={ticketQuery} onChange={e=>setTicketQuery(e.target.value)}/></label><select className="compact-select" aria-label={t("优先级")} value={priorityFilter} onChange={e=>setPriorityFilter(e.target.value)}><option value="">{t("全部等级")}</option>{[0,1,2].map(i=><option value={i} key={i}>{levelName(i)}</option>)}</select><ToolButton disabled={busy||loading} onClick={()=>{setError("");void refreshAll();}}>{t("刷新")}</ToolButton><button className="compact" disabled={hasOpen||busy||loading||!tickets} onClick={()=>setCreating(true)}>{t("新建工单")}</button></div>
      <Segmented label={t("工单状态")} options={[{value:"all",label:t("全部")},{value:"open",label:t("未关闭")},{value:"closed",label:t("已关闭")}]} value={ticketFilter} onChange={setTicketFilter}/>
      {hasOpen&&tickets&&<p className="muted">{t("已有未关闭工单")}</p>}
      {error&&<p role="alert" className="inline-error">{t(error)}</p>}
       {listError&&<p role="alert" className="inline-error">{t(listError)}</p>}
      {!tickets&&loading&&<p role="status">{t("正在读取…")}</p>}

      <div className="card order-list ticket-list">{filteredTickets?.length===0&&<p className="empty-state muted">{t(tickets?.length===0?"暂无工单":"暂无记录")}</p>}{filteredTickets?.map(t=><button className="order-row history-row ticket-history-row" aria-pressed={selected===t.id} disabled={busy} key={t.id} onClick={()=>{openedTicket.current=t.id;setSelected(t.id);setShowTicket(true);setCreating(false);setClosing(false);setReply("");setReplyImages([]);if(selected===t.id){setDetail(null);void refreshDetail(t.id)}}}><span><strong>{t.subject}</strong><small>#{t.id} · {date(t.updated_at)}</small></span><span className={"status-chip "+(t.level===2?"warning":"neutral")}>{levelName(t.level)}</span><span className={"status-chip "+(t.status===1?"neutral":t.reply_status===1?"success":"warning")}>{ticketStatus(t)}</span><Icon name="chevron" size={15}/></button>)}</div>
    </section>
     {visible&&(creating||showTicket)&&<Modal variant={creating?"ticket-create":"ticket-chat"} title={t(creating?"新建工单":"工单会话")} busy={busy} error={error} onClose={()=>{openedTicket.current=null;setCreating(false);setShowTicket(false);setClosing(false)}}><div className="support-column">
       {configError&&<div role="alert" className="inline-error">{t("图片上传设置读取失败")}：{t(configError)} <button className="text-link" disabled={busy||configLoading} onClick={()=>void readConfig()}>{t("重试")}</button></div>}
       {!creating&&!ticketPresent&&<div role="alert" className="inline-error">{t("工单列表未确认，请刷新核对")}<button className="text-link" disabled={busy||loading} onClick={()=>void refreshAll()}>{t("重试")}</button></div>}
       {!creating&&detailError&&<div role="alert" className="inline-error">{t(detailError)} <button className="text-link" disabled={busy} onClick={()=>{if(selected!==null)void refreshDetail(selected)}}>{t("重试")}</button></div>}
      {creating?<><label>{t("标题 *")}<input maxLength={255} required value={subject} disabled={busy} onChange={e=>setSubject(e.target.value)}/></label>
        <div className="form-field"><span>{t("优先级")}</span><Segmented label={t("优先级")} options={[0,1,2].map(i=>({value:String(i),label:levelName(i)}))} value={String(priority)} onChange={v=>setPriority(Number(v))} disabled={busy}/></div>
        <label>{t("内容 *")}<textarea required rows={5} value={body} disabled={busy} onChange={e=>setBody(e.target.value)}/></label>
         <AttachmentsEditor enabled={enabled===true} images={images} setImages={setImages} busy={busy} upload={file=>upload(file,"new")}/>
         <div className="ticket-submit"><button disabled={busy||!subject.trim()||!body.trim()||hasOpen||(images.length>0&&!enabled)} onClick={()=>void run(async()=>{let confirmed=false;try{await invoke("create_ticket",{subject,level:priority,message:body,images});confirmed=true;setSubject("");setBody("");setImages([]);setCreating(false);showToast(t("工单已创建"),"success");}finally{const rows=await load();if(confirmed&&rows){const newest=rows.find(t=>t.status===0);if(newest){openedTicket.current=newest.id;setShowTicket(true);setSelected(newest.id);await refreshDetail(newest.id);}}}})}>{t("提交工单")}</button></div>
       </>:active?<><div className="ticket-detail-head"><div><h2>{active.subject}</h2><p className="muted">#{active.id} · {levelName(active.level)}</p></div><div className="ticket-detail-actions"><span className={"status-chip "+(active.status===1?"neutral":"warning")}>{ticketStatus(active)}</span>{active.status===0&&(closing?<div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setClosing(false)}>{t("返回")}</button><button disabled={busy||!ticketPresent||!!detailError} onClick={()=>void run(async()=>{try{await invoke("close_ticket",{id:active.id});setClosing(false);showToast(t("工单已关闭"),"success");}finally{await refreshAll(active.id);}})}>{t("确认关闭")}</button></div>:<button className="secondary" disabled={busy||!ticketPresent||!!detailError} onClick={()=>setClosing(true)}>{t("关闭工单")}</button>)}</div></div>
        <div className="ticket-thread">{active.message?.map(m=><article key={m.id} className={"ticket-message"+(m.is_me?" mine":"")}><small>{m.is_me?t("我"):t("客服")} · {new Date(m.created_at*1000).toLocaleString(currentLocale())}</small><div className="ticket-bubble"><div className="plain-content">{m.message}</div><div className="attachments">{Array.from(new Set([...m.images,...m.linked_images])).map(path=><Attachment key={path} path={path}/>)}</div></div></article>)}</div>
        {active.status===0&&<>{replyUncertain&&<div role="alert" className="inline-error">{t("上次操作结果未确认，请核对会话后再发送。") }<button className="secondary" disabled={busy||loading||!ticketPresent||!!detailError} onClick={()=>{setUncertainReplies(old=>{const next=new Set(old);next.delete(active.id);return next});setReply("");setReplyImages([]);setError("")}}>{t("已核对，重新操作")}</button></div>}<div className="ticket-compose"><label className="form-field"><textarea aria-label={t("回复内容")} placeholder={t("回复内容")} rows={2} value={reply} disabled={busy} onChange={e=>setReply(e.target.value)}/></label>

         <button disabled={busy||!ticketPresent||!!detailError||replyUncertain||!reply.trim()||(replyImages.length>0&&!enabled)} onClick={()=>void run(async()=>{try{await invoke("reply_ticket",{id:active.id,message:reply,images:replyImages});setReply("");setReplyImages([]);showToast(t("回复已发送"),"success");}catch(e){if(String(e).includes("未确认"))setUncertainReplies(old=>new Set([...old,active.id]));throw e;}finally{await refreshAll(active.id);}})}>{t("发送回复")}</button></div>        <AttachmentsEditor enabled={enabled===true} images={replyImages} setImages={setReplyImages} busy={busy} upload={file=>upload(file,"reply")}/>
</>}
      </>:<div role="status">{selected===null?t("选择工单，或创建新工单"):t("正在读取会话…")}</div>}
    </div></Modal>}
  </section>;
}
function Notices({visible}:{visible:boolean}){
  const [page,setPage]=useState(1),[data,setData]=useState<NoticePage|null>(null),[revision,setRevision]=useState(0),[error,setError]=useState(""),[loading,setLoading]=useState(false);
   useEffect(()=>{if(!visible)return;let live=true;setLoading(true);setError("");setData(null);invoke<NoticePage>("notices",{page}).then(r=>{if(live)setData(r)}).catch(e=>{if(live)setError(String(e))}).finally(()=>{if(live)setLoading(false)});return()=>{live=false};},[visible,page,revision]);
  return <section className="card support-column" hidden={!visible}><div className="section-head"><h2>{t("公告")}</h2><button className="secondary compact" disabled={loading} onClick={()=>setRevision(v=>v+1)}>{t("刷新")}</button></div>
    {error&&<p role="alert" className="inline-error">{t(error)}</p>}{loading&&!data&&<p role="status">{t("正在读取公告…")}</p>}{data?.data.length===0&&<p>{t("暂无公告")}</p>}
    {data?.data.map(n=><article className="notice-article" key={n.id}><NoticeContent notice={n}/></article>)}
    {data&&data.total>5&&<div className="button-row"><button className="secondary" disabled={page<=1||loading} onClick={()=>setPage(p=>p-1)}>{t("上一页")}</button><button className="secondary" disabled={page*5>=data.total||loading} onClick={()=>setPage(p=>p+1)}>{t("下一页")}</button></div>}</section>;
}
export function SupportPanel({visible,onBusy,onBack}:{visible:boolean;onBusy:(v:boolean)=>void;onBack:()=>void}){
  const [tab,setTab]=useState<"tickets"|"notices">("tickets");
  return <section hidden={!visible} className="commerce-view"><PageHeader onBack={onBack} title={t("工单")}><Segmented label={t("支持导航")} options={[{value:"tickets",label:t("工单")},{value:"notices",label:t("公告")}]} value={tab} onChange={setTab}/></PageHeader>
    <Tickets visible={visible&&tab==="tickets"} onBusy={onBusy}/><Notices visible={visible&&tab==="notices"}/></section>;
}
