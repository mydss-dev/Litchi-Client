import {Icon,Modal,PageHeader,ToolButton,Segmented} from "./ui";
import {t,currentLocale,useLocale} from "./i18n";
import {createElement,useCallback,useEffect,useMemo,useRef,useState,type ReactNode} from "react";
import {invoke} from "@tauri-apps/api/core";
import {date} from "./account";

type Message={id:number;is_me:boolean;message:string;images:string[];linked_images:string[];created_at:number};
type Ticket={id:number;subject:string;level:number;status:number;reply_status:number;message:Message[]|null;updated_at:number};
type Notice={id:number;title:string;content:string;img_url:string|null;created_at:number;tags:string[]};
type NoticePage={data:Notice[];total:number};
type Knowledge={id:number;category:string;title:string;body:string|null;updated_at:number};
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
export function HomeNotice({visible}:{visible:boolean}){
 const [notice,setNotice]=useState<Notice|null>(null),[dismiss,setDismiss]=useState<number|null>(null),[open,setOpen]=useState(false),[error,setError]=useState("");
 useEffect(()=>{if(!visible)return;let active=true;invoke<NoticePage>("notices",{page:1}).then(data=>{if(active){setNotice(data.data[0]??null);setError("")}}).catch(e=>{if(active)setError(String(e))});return()=>{active=false}},[visible]);
 if(!visible)return null;
 if(error)return <div className="home-banner warning-note" role="status">{t("公告读取失败")}<span title={error} className="muted">{t("请稍后重试")}</span></div>;
 if(!notice||notice.id===dismiss)return null;
 return <><div className="home-banner home-announcement"><svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round"><path d="M4 10h5l9-5v14l-9-5H4zM9 14l2 6"/></svg><strong title={notice.title}>{notice.title}</strong><button className="text-link" onClick={()=>setOpen(true)}>{t("查看详情")} ›</button><button className="icon-button" aria-label={t("关闭公告")} onClick={()=>setDismiss(notice.id)}>×</button></div>{open&&<Modal title={t("公告")} onClose={()=>setOpen(false)}><NoticeContent notice={notice}/></Modal>}</>;
}
export function LoginNotice(){
  const [notice,setNotice]=useState<Notice|null>(null),[error,setError]=useState("");
  const dialog=useRef<HTMLDialogElement>(null);
  useEffect(()=>{let live=true;invoke<Notice|null>("popup_notice").then(n=>{if(live)setNotice(n);}).catch(e=>{if(live)setError(t("登录公告读取失败：")+String(e));});return()=>{live=false};},[]);
  useEffect(()=>{if(notice&&dialog.current&&!dialog.current.open)dialog.current.showModal();},[notice]);
  return <>{error&&<div role="status" className="notice">{t(error)}</div>}{notice&&<dialog ref={dialog} className="notice-dialog" onClose={()=>setNotice(null)} aria-label={t("登录公告")}><NoticeContent notice={notice}/><button onClick={()=>dialog.current?.close()}>{t("关闭")}</button></dialog>}</>;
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
  const [tickets,setTickets]=useState<Ticket[]|null>(null),[enabled,setEnabled]=useState(false),[selected,setSelected]=useState<number|null>(null),[detail,setDetail]=useState<Ticket|null>(null);
  const [busy,setBusy]=useState(false),[loading,setLoading]=useState(false),[error,setError]=useState(""),[notice,setNotice]=useState("");
  const [showTicket,setShowTicket]=useState(false),[creating,setCreating]=useState(false),[subject,setSubject]=useState(""),[priority,setPriority]=useState(1),[body,setBody]=useState(""),[images,setImages]=useState<string[]>([]);
  const [reply,setReply]=useState(""),[replyImages,setReplyImages]=useState<string[]>([]),[closing,setClosing]=useState(false);
  const action=useRef(false),revision=useRef(0);
  const load=useCallback(async()=>{
    const request=++revision.current;setLoading(true);
    try{const [rows,allow]=await Promise.all([invoke<Ticket[]>("tickets"),invoke<boolean>("ticket_image_enabled")]);if(request!==revision.current)return;setEnabled(allow);
      const sorted=[...rows].sort((a,b)=>b.updated_at-a.updated_at);setTickets(sorted);setSelected(old=>old&&sorted.some(t=>t.id===old)?old:sorted[0]?.id??null);
    }catch(e){if(request===revision.current)setError(t("读取工单失败：")+String(e));}
    finally{if(request===revision.current)setLoading(false);}
  },[]);
  useEffect(()=>{if(visible){setError("");void load();}},[visible,load]);
  useEffect(()=>{
    if(!visible||selected===null)return;
    let alive=true,reading=false;
    async function refresh(){
      if(reading||action.current)return;reading=true;
      try{const value=await invoke<Ticket>("ticket_detail",{id:selected});if(alive)setDetail(value);}
      catch(e){if(alive)setError(t("读取会话失败：")+String(e));}
      finally{reading=false;}
    }
    void refresh();const timer=window.setInterval(refresh,15000);return()=>{alive=false;clearInterval(timer)};
  },[visible,selected]);
  const active=detail?.id===selected?detail:null;
  const filteredTickets=tickets?.filter(t=>(ticketFilter==="all"||ticketFilter==="open"&&t.status!==1||ticketFilter==="closed"&&t.status===1)&&(!priorityFilter||t.level===Number(priorityFilter))&&t.subject.toLowerCase().includes(ticketQuery.trim().toLowerCase()));
  const hasOpen=tickets?.some(t=>t.status===0)??true;
  async function run(op:()=>Promise<void>){if(action.current)return;action.current=true;setBusy(true);onBusy(true);setError("");setNotice("");try{await op();}catch(e){setError(String(e));}finally{action.current=false;setBusy(false);onBusy(false);}}
  async function upload(file:File,compose:"new"|"reply"){
    await run(async()=>{
      if(!["image/png","image/jpeg","image/gif","image/webp"].includes(file.type)||file.size<1||file.size>5*1024*1024)throw new Error(t("仅支持5 MB以内的PNG、JPEG、GIF、WebP"));
      const result=await invoke<{url:string;size:number}>("upload_ticket_image",{encoded:await toEncoded(file)});
      const existing=compose==="new"?images:replyImages;
      if(existing.length>=5||!ticketPath(result.url))throw new Error(t("图片响应异常"));
      (compose==="new"?setImages:setReplyImages)(old=>[...old,result.url]);
    });
  }
  async function refreshDetail(id:number){try{setDetail(await invoke<Ticket>("ticket_detail",{id}));}catch(e){setError(t("会话未能刷新：")+String(e));}await load();}
  return <section className="ticket-view" hidden={!visible}>
    <section className="support-column">
      <div className="history-tools"><label className="search-field"><Icon name="search" size={16}/><input aria-label={t("搜索工单")} placeholder={t("搜索工单")} value={ticketQuery} onChange={e=>setTicketQuery(e.target.value)}/></label><select className="compact-select" aria-label={t("优先级")} value={priorityFilter} onChange={e=>setPriorityFilter(e.target.value)}><option value="">{t("全部等级")}</option>{[0,1,2].map(i=><option value={i} key={i}>{levelName(i)}</option>)}</select><ToolButton disabled={busy||loading} onClick={()=>{setError("");void load();}}>{t("刷新")}</ToolButton><button className="compact" disabled={hasOpen||busy||loading||!tickets} onClick={()=>setCreating(true)}>{t("新建工单")}</button></div>
      <Segmented label={t("工单状态")} options={[{value:"all",label:t("全部")},{value:"open",label:t("未关闭")},{value:"closed",label:t("已关闭")}]} value={ticketFilter} onChange={setTicketFilter}/>
      {hasOpen&&tickets&&<p className="muted">{t("已有未关闭工单")}</p>}
      {error&&<p role="alert" className="inline-error">{t(error)}</p>}
      {notice&&<p role="status" className="commerce-notice">{t(notice)}</p>}
      {!tickets&&loading&&<p role="status">{t("正在读取…")}</p>}

      <div className="card order-list ticket-list">{filteredTickets?.length===0&&<p className="empty-state muted">{t(tickets?.length===0?"暂无工单":"暂无记录")}</p>}{filteredTickets?.map(t=><button className="order-row history-row ticket-history-row" aria-pressed={selected===t.id} disabled={busy} key={t.id} onClick={()=>{setSelected(t.id);setShowTicket(true);setCreating(false);setClosing(false);setReply("");setReplyImages([]);}}><span><strong>{t.subject}</strong><small>#{t.id} · {date(t.updated_at)}</small></span><span className={"status-chip "+(t.level===2?"warning":"neutral")}>{levelName(t.level)}</span><span className={"status-chip "+(t.status===1?"neutral":t.reply_status===1?"success":"warning")}>{ticketStatus(t)}</span><Icon name="chevron" size={15}/></button>)}</div>
    </section>
    {visible&&(creating||showTicket)&&<Modal title={t(creating?"新建工单":"工单会话")} busy={busy} error={error} notice={notice} onClose={()=>{setCreating(false);setShowTicket(false);setClosing(false)}}><div className="support-column">
      {creating?<><label>{t("标题 *")}<input maxLength={255} required value={subject} disabled={busy} onChange={e=>setSubject(e.target.value)}/></label>
        <label>{t("优先级")}<select value={priority} onChange={e=>setPriority(Number(e.target.value))} disabled={busy}>{[0,1,2].map(i=><option key={i} value={i}>{levelName(i)}</option>)}</select></label>
        <label>{t("内容 *")}<textarea required rows={5} value={body} disabled={busy} onChange={e=>setBody(e.target.value)}/></label>
        <AttachmentsEditor enabled={enabled} images={images} setImages={setImages} busy={busy} upload={file=>upload(file,"new")}/>
        <div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setCreating(false)}>{t("返回")}</button><button disabled={busy||!subject.trim()||!body.trim()||hasOpen||(images.length>0&&!enabled)} onClick={()=>void run(async()=>{try{await invoke("create_ticket",{subject,level:priority,message:body,images});setSubject("");setBody("");setImages([]);setCreating(false);setNotice(t("工单已创建"));const rows=await invoke<Ticket[]>("tickets");const newest=[...rows].filter(t=>t.status===0).sort((a,b)=>b.updated_at-a.updated_at)[0];if(newest){setShowTicket(true);setSelected(newest.id);setDetail(await invoke<Ticket>("ticket_detail",{id:newest.id}));}}finally{await load();}})}>{t("提交工单")}</button></div>
      </>:active?<><div className="section-head"><h2>{active.subject}</h2><span>{ticketStatus(active)}</span></div><p className="muted">#{active.id} · {levelName(active.level)}</p>
        <div className="ticket-thread">{active.message?.map(m=><article key={m.id} className={"ticket-message"+(m.is_me?" mine":"")}><small>{m.is_me?t("我"):t("客服")} · {new Date(m.created_at*1000).toLocaleString(currentLocale())}</small><div className="ticket-bubble"><div className="plain-content">{m.message}</div><div className="attachments">{Array.from(new Set([...m.images,...m.linked_images])).map(path=><Attachment key={path} path={path}/>)}</div></div></article>)}</div>
        {active.status===0&&<><label>{t("回复内容")}<textarea rows={3} value={reply} disabled={busy} onChange={e=>setReply(e.target.value)}/></label>
        <AttachmentsEditor enabled={enabled} images={replyImages} setImages={setReplyImages} busy={busy} upload={file=>upload(file,"reply")}/>
        <button disabled={busy||!reply.trim()||(replyImages.length>0&&!enabled)} onClick={()=>void run(async()=>{try{await invoke("reply_ticket",{id:active.id,message:reply,images:replyImages});setReply("");setReplyImages([]);setNotice(t("回复已发送"));}finally{await refreshDetail(active.id);}})}>{t("发送回复")}</button>
        {closing?<div className="button-row"><button className="secondary" disabled={busy} onClick={()=>setClosing(false)}>{t("返回")}</button><button disabled={busy} onClick={()=>void run(async()=>{try{await invoke("close_ticket",{id:active.id});setClosing(false);setNotice(t("工单已关闭"));}finally{await refreshDetail(active.id);}})}>{t("确认关闭")}</button></div>:<button className="secondary" disabled={busy} onClick={()=>setClosing(true)}>{t("关闭工单")}</button>}</>}
      </>:<div role="status">{selected===null?t("选择工单，或创建新工单"):t("正在读取会话…")}</div>}
    </div></Modal>}
  </section>;
}
function Notices({visible}:{visible:boolean}){
  const [page,setPage]=useState(1),[data,setData]=useState<NoticePage|null>(null),[revision,setRevision]=useState(0),[error,setError]=useState(""),[loading,setLoading]=useState(false);
  useEffect(()=>{if(!visible)return;let live=true;setLoading(true);setError("");invoke<NoticePage>("notices",{page}).then(r=>{if(live)setData(r)}).catch(e=>{if(live)setError(String(e))}).finally(()=>{if(live)setLoading(false)});return()=>{live=false};},[visible,page,revision]);
  return <section className="card support-column" hidden={!visible}><div className="section-head"><h2>{t("公告")}</h2><button className="secondary compact" disabled={loading} onClick={()=>setRevision(v=>v+1)}>{t("刷新")}</button></div>
    {error&&<p role="alert" className="inline-error">{t(error)}</p>}{loading&&!data&&<p role="status">{t("正在读取公告…")}</p>}{data?.data.length===0&&<p>{t("暂无公告")}</p>}
    {data?.data.map(n=><article className="notice-article" key={n.id}><NoticeContent notice={n}/></article>)}
    {data&&data.total>5&&<div className="button-row"><button className="secondary" disabled={page<=1||loading} onClick={()=>setPage(p=>p-1)}>{t("上一页")}</button><button className="secondary" disabled={page*5>=data.total||loading} onClick={()=>setPage(p=>p+1)}>{t("下一页")}</button></div>}</section>;
}
function KnowledgeBase({visible}:{visible:boolean}){
  const language=useLocale();
  const [query,setQuery]=useState(""),[keyword,setKeyword]=useState(""),[revision,setRevision]=useState(0),[data,setData]=useState<Record<string,Knowledge[]>|null>(null);
  const [selected,setSelected]=useState<number|null>(null),[article,setArticle]=useState<Knowledge|null>(null),[loading,setLoading]=useState(false),[error,setError]=useState("");
  useEffect(()=>{if(!visible)return;let live=true;setLoading(true);setError("");invoke<Record<string,Knowledge[]>>("knowledge",{keyword,language}).then(r=>{if(live){setData(r);setSelected(old=>old&&Object.values(r).flat().some(k=>k.id===old)?old:Object.values(r).flat()[0]?.id??null);}}).catch(e=>{if(live)setError(String(e))}).finally(()=>{if(live)setLoading(false)});return()=>{live=false};},[visible,keyword,revision,language]);
  useEffect(()=>{setSelected(null);setArticle(null);setData(null);},[language]);
  useEffect(()=>{if(!visible||selected===null)return;let live=true;setArticle(null);invoke<Knowledge>("knowledge_detail",{id:selected}).then(r=>{if(live)setArticle(r)}).catch(e=>{if(live)setError(String(e))});return()=>{live=false};},[visible,selected,revision]);
  return <section className="support-grid" hidden={!visible}><section className="card support-column"><h2>{t("使用帮助")}</h2><form onSubmit={e=>{e.preventDefault();setKeyword(query);setRevision(r=>r+1);}}><div className="auth-code-row"><input value={query} onChange={e=>setQuery(e.target.value)} aria-label={t("搜索文档")} placeholder={t("搜索文档")}/><button type="submit" className="secondary compact" disabled={loading}>{t("搜索")}</button></div></form>
  {error&&<p role="alert" className="inline-error">{t(error)}</p>}{loading&&!data&&<p role="status">{t("正在读取…")}</p>}{data&&Object.keys(data).length===0&&<p>{t("暂无文档")}</p>}
  {data&&Object.entries(data).map(([category,items])=><div className="support-column" key={category}><h3>{category}</h3>{items.map(k=><button key={k.id} className="secondary" aria-pressed={selected===k.id} onClick={()=>{setError("");setSelected(k.id);}}>{k.title}</button>)}</div>)}</section>
  <section className="card support-column">{article?.id===selected?<><h2>{article.title}</h2><RichText content={article.body??""}/></>:<p>{selected===null?t("选择文档"):t("正在读取文档…")}</p>}</section></section>;
}
export function SupportPanel({visible,onBusy,onBack}:{visible:boolean;onBusy:(v:boolean)=>void;onBack:()=>void}){
  const [tab,setTab]=useState<"tickets"|"notices"|"knowledge">("tickets");
  return <section hidden={!visible} className="commerce-view"><PageHeader onBack={onBack} title={t("帮助与工单")}><Segmented label={t("支持导航")} options={[{value:"tickets",label:t("工单")},{value:"notices",label:t("公告")},{value:"knowledge",label:t("使用帮助")}]} value={tab} onChange={setTab}/></PageHeader>
    <Tickets visible={visible&&tab==="tickets"} onBusy={onBusy}/><Notices visible={visible&&tab==="notices"}/><KnowledgeBase visible={visible&&tab==="knowledge"}/></section>;
}
