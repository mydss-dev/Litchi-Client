import { useCallback,useEffect, useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import "./style.css";
import { AccountPanel } from "./account";
import { CommercePanel } from "./commerce";

type Node = { id: number; name: string; protocol: string };
type LoginResult = { requires_two_factor: boolean; nodes: Node[]; node_error: string | null; session_error: string | null };
type NetworkMode = "system" | "tun";
type Status = { connected: boolean; mode: NetworkMode | null; holding: boolean; kill_switch: boolean; tun_available: boolean; message: string | null };
const disconnected: Status = {connected:false,mode:null,holding:false,kill_switch:false,tun_available:false,message:null};
function App() {
  const [challenge, setChallenge] = useState(false);
  const [page,setPage]=useState<"connection"|"commerce">("connection");
  const [commerceBusy,setCommerceBusy]=useState(false);
  const [accountRevision,setAccountRevision]=useState(0);
  const onAccountChanged=useCallback(()=>setAccountRevision(r=>r+1),[]);

  const [nodes, setNodes] = useState<Node[] | null>(null);
  const [selected, setSelected] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [restoring,setRestoring]=useState(true);
  const [restoreFailed,setRestoreFailed]=useState(false);
  const [sessionError,setSessionError]=useState<string|null>(null);
  const [state, setState] = useState<Status>(disconnected);
  const [mode,setMode]=useState<NetworkMode>("system");
  const [killSwitch,setKillSwitch]=useState(false);
  const [error, setError] = useState("");
  const [nodeError,setNodeError]=useState<string|null>(null);
  useEffect(() => {
    let alive = true;
    const read = () => invoke<Status>("status").then(s => { if (alive) setState(s); }).catch(() => {
      if (alive) setState(previous=>({...previous,message:"无法读取本地连接状态"}));
    });
    void read();
    const timer = window.setInterval(read, 1500);
    return () => {alive=false; clearInterval(timer);};
  }, []);
  async function operation(action: () => Promise<void>) {
    if (busy) return;
    setBusy(true);setError("");
    try { await action(); setState(await invoke<Status>("status")); }
    catch(e) { setError(String(e)); try { setState(await invoke<Status>("status")); } catch { /* preserve last known state */ } }
    finally {setBusy(false);}
  }
  function applyLogin(result:LoginResult) {
    setPage("connection");
    setNodes(result.nodes);setSelected(result.nodes[0]?.id??null);setNodeError(result.node_error);
    setSessionError(result.session_error);
    setRestoreFailed(false);
  }
  async function restore() {
    setRestoring(true);setError("");setRestoreFailed(false);
    try {
      const result=await invoke<LoginResult|null>("restore_session");
      if(result)applyLogin(result);
    }catch(e){setError(String(e));setRestoreFailed(true);}
    finally{setRestoring(false);}
  }
  useEffect(()=>{void restore()},[]);
  async function login(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const email = String(data.get("email") ?? "");
    const password = String(data.get("password") ?? "");
    (form.elements.namedItem("password") as HTMLInputElement).value="";
    await operation(async () => {
      const result = await invoke<LoginResult>("login", { email, password });
      if(result.requires_two_factor) setChallenge(true);
      else applyLogin(result);
    });
  }
  async function completeChallenge(event:FormEvent<HTMLFormElement>) {
    event.preventDefault();const form=event.currentTarget;const code=String(new FormData(form).get("code")??"");
    await operation(async()=>{const result=await invoke<LoginResult>("login_two_factor",{code});setChallenge(false);applyLogin(result);});
  }
  return <main>
    <header><span className="brand">Litchi</span><span className="preview">Windows 预览</span>{nodes!==null&&<nav className="desktop-nav" aria-label="主导航"><button className="secondary compact" aria-current={page==="connection"?"page":undefined} onClick={()=>setPage("connection")}>连接</button><button className="secondary compact" aria-current={page==="commerce"?"page":undefined} onClick={()=>setPage("commerce")}>套餐与订单</button></nav>}</header>
    {restoring?<section className="login card" role="status">正在恢复登录…</section>:nodes === null ? <section className="login card">
      <h1>{challenge?"二次验证":"登录"}</h1>
      {restoreFailed&&!challenge&&<button className="secondary" disabled={busy} onClick={()=>void restore()}>重试恢复登录</button>}
      {challenge?<form onSubmit={completeChallenge}>
        <label>验证码或恢复码<input name="code" autoComplete="one-time-code" required disabled={busy}/></label>
        <button disabled={busy} type="submit">{busy?"验证中…":"验证"}</button>
        <button disabled={busy} type="button" className="secondary" onClick={()=>void operation(async()=>{const warning=await invoke<string|null>("logout");setChallenge(false);setSessionError(warning);})}>返回登录</button>
      </form>:<form onSubmit={login}>
        <label>邮箱<input name="email" autoComplete="username" type="email" required disabled={busy}/></label>
        <label>密码<input name="password" autoComplete="current-password" type="password" required disabled={busy}/></label>
        <button type="submit" disabled={busy}>{busy ? "登录中…" : "登录"}</button>
      </form>}
    </section> : <><section className="workspace" hidden={page!=="connection"}>
      <div className="card connection">
        <p className="eyebrow">{state.mode==="tun"?"TUN":"系统代理"}</p>
        <h1>{state.holding?"断网保护中":state.connected?"已连接":state.message?"连接异常":"未连接"}</h1>
        <label>节点<select value={selected ?? ""} disabled={busy || state.connected || state.holding || !!state.message} onChange={e=>setSelected(Number(e.target.value))}>
          {nodes.length===0&&<option value="">暂无可用节点</option>}
          {nodes.map(n=><option key={n.id} value={n.id}>{n.name} · {n.protocol}</option>)}
        </select></label>
        <label>连接模式<select value={state.connected&&state.mode?state.mode:mode} disabled={busy||state.holding||!!state.message} onChange={e=>{
          const next=e.target.value as NetworkMode;
          if(state.connected) void operation(async()=>{await invoke("switch_network",{mode:next,killSwitch:state.kill_switch});setMode(next);});
          else setMode(next);
        }}>
          <option value="system">系统代理</option>
          <option value="tun" disabled={!state.tun_available}>TUN{state.tun_available?"":"（安全安装后可用）"}</option>
        </select></label>
        <label className="toggle-row" title={(state.mode??mode)==="system"?"仅保护使用系统代理的应用":"TUN 防泄漏保护"}><span>断网保护</span><input role="switch" type="checkbox" checked={state.connected?state.kill_switch:killSwitch} disabled={busy||state.holding||!!state.message} onChange={e=>{
          const enabled=e.target.checked;
          if(state.connected&&state.mode)void operation(async()=>{await invoke("switch_network",{mode:state.mode,killSwitch:enabled});setKillSwitch(enabled);});
          else setKillSwitch(enabled);
        }}/></label>
        <button disabled={busy || (selected===null&&!state.connected&&!state.holding&&!state.message)} onClick={()=>void operation(async()=> {
          if(state.connected || state.holding || state.message) await invoke("disconnect");
          else await invoke("connect", {id:selected,mode,killSwitch});
        })}>{busy?"处理中…":state.connected?"断开连接":state.holding?"解除断网保护":state.message?"清理连接":"连接"}</button>
        {nodeError&&<div role="status">{nodeError}</div>}
        <button className="secondary" disabled={busy||state.connected||state.holding||!!state.message} onClick={()=>void operation(async()=>{const updated=await invoke<Node[]>("refresh_nodes");setNodes(updated);setSelected(updated.find(n=>n.id===selected)?.id??updated[0]?.id??null);setNodeError(null);})}>刷新节点</button>
        <button className="secondary" disabled={busy||commerceBusy||state.connected||state.holding||!!state.message} onClick={()=>void operation(async()=>{const warning=await invoke<string|null>("logout");setNodes(null);setSelected(null);setSessionError(warning);})}>退出登录</button>
      </div>
      <div className="account-stack"><AccountPanel revision={accountRevision}/></div>
    </section><CommercePanel visible={page==="commerce"} onBusy={setCommerceBusy} onAccountChanged={onAccountChanged}/></>}
    {(error || state.message) && <div role="alert" className="notice">{error || state.message}</div>}
    {sessionError&&<div role="status" className="notice">{sessionError}</div>}
  </main>;
}
createRoot(document.getElementById("root")!).render(<App/>);
