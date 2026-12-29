import { useEffect, useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import "./style.css";

type Node = { id: number; name: string; protocol: string };
type LoginResult = { requires_two_factor: boolean; nodes: Node[]; node_error: string | null };
type Status = { connected: boolean; message: string | null };
function App() {
  const [challenge, setChallenge] = useState(false);
  const [nodes, setNodes] = useState<Node[] | null>(null);
  const [selected, setSelected] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [state, setState] = useState<Status>({ connected: false, message: null });
  const [error, setError] = useState("");
  const [nodeError,setNodeError]=useState<string|null>(null);
  useEffect(() => {
    let alive = true;
    const read = () => invoke<Status>("status").then(s => { if (alive) setState(s); }).catch(() => {
      if (alive) setState({connected: false, message: "无法读取本地连接状态"});
    });
    void read();
    const timer = window.setInterval(read, 1500);
    return () => {alive=false; clearInterval(timer);};
  }, []);
  async function operation(action: () => Promise<void>) {
    if (busy) return;
    setBusy(true);setError("");
    try { await action(); setState(await invoke<Status>("status")); }
    catch(e) { setError(String(e)); }
    finally {setBusy(false);}
  }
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
      else {setNodes(result.nodes);setSelected(result.nodes[0]?.id ?? null);setNodeError(result.node_error);}
    });
  }
  async function completeChallenge(event:FormEvent<HTMLFormElement>) {
    event.preventDefault();const form=event.currentTarget;const code=String(new FormData(form).get("code")??"");
    await operation(async()=>{const result=await invoke<LoginResult>("login_two_factor",{code});setChallenge(false);setNodes(result.nodes);setSelected(result.nodes[0]?.id??null);setNodeError(result.node_error);});
  }
  return <main>
    <header><span className="brand">Litchi</span><span className="preview">Windows 预览</span></header>
    {nodes === null ? <section className="login card">
      <h1>{challenge?"二次验证":"登录"}</h1>
      {challenge?<form onSubmit={completeChallenge}>
        <label>验证码或恢复码<input name="code" autoComplete="one-time-code" required disabled={busy}/></label>
        <button disabled={busy} type="submit">{busy?"验证中…":"验证"}</button>
        <button disabled={busy} type="button" className="secondary" onClick={()=>void operation(async()=>{await invoke("logout");setChallenge(false);})}>返回登录</button>
      </form>:<form onSubmit={login}>
        <label>邮箱<input name="email" autoComplete="username" type="email" required disabled={busy}/></label>
        <label>密码<input name="password" autoComplete="current-password" type="password" required disabled={busy}/></label>
        <button type="submit" disabled={busy}>{busy ? "登录中…" : "登录"}</button>
      </form>}
    </section> : <section className="workspace">
      <div className="card connection">
        <p className="eyebrow">系统代理</p>
        <h1>{state.connected ? "已连接" : "未连接"}</h1>
        <label>节点<select value={selected ?? ""} disabled={busy || state.connected} onChange={e=>setSelected(Number(e.target.value))}>
          {nodes.length===0&&<option value="">暂无可用节点</option>}
          {nodes.map(n=><option key={n.id} value={n.id}>{n.name} · {n.protocol}</option>)}
        </select></label>
        <button disabled={busy || selected===null} onClick={()=>void operation(async()=> {
          if(state.connected || state.message) await invoke("disconnect");
          else await invoke("connect", {id:selected});
        })}>{busy?"处理中…":state.connected?"断开连接":state.message?"清理连接":"连接"}</button>
        {nodeError&&<div role="status">{nodeError}</div>}
        <button className="secondary" disabled={busy||state.connected} onClick={()=>void operation(async()=>{const updated=await invoke<Node[]>("refresh_nodes");setNodes(updated);setSelected(updated.find(n=>n.id===selected)?.id??updated[0]?.id??null);setNodeError(null);})}>刷新节点</button>
        <button className="secondary" disabled={busy||state.connected} onClick={()=>void operation(async()=>{await invoke("logout");setNodes(null);setSelected(null);})}>退出登录</button>
      </div>
    </section>}
    {(error || state.message) && <div role="alert" className="notice">{error || state.message}</div>}
  </main>;
}
createRoot(document.getElementById("root")!).render(<App/>);
