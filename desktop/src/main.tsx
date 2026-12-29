import { useCallback,useEffect, useRef,useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./style.css";
import { AccountPanel } from "./account";
import { CommercePanel } from "./commerce";
import {AuthPanel,type LoginResult} from "./auth";
import {SupportPanel,LoginNotice} from "./support";
import {BenefitsPanel} from "./benefits";
import {SecurityPanel,type ResetResult} from "./security";

import {NodePicker,type Node,type DelayResult} from "./nodes";
type NetworkMode = "system" | "tun";
type Status = { connected: boolean; selection:number|null; auto_node:number|null; mode: NetworkMode | null; holding: boolean; kill_switch: boolean; tun_available: boolean; message: string | null };
const disconnected: Status = {connected:false,selection:null,auto_node:null,mode:null,holding:false,kill_switch:false,tun_available:false,message:null};
function App() {
  const [page,setPage]=useState<"connection"|"commerce"|"support"|"benefits"|"security">("connection");
  const [commerceBusy,setCommerceBusy]=useState(false);
  const [supportBusy,setSupportBusy]=useState(false);
  const [benefitsBusy,setBenefitsBusy]=useState(false);
  const [securityBusy,setSecurityBusy]=useState(false);
  const [securityResetting,setSecurityResetting]=useState(false);
  const [accountRevision,setAccountRevision]=useState(0);
  const onAccountChanged=useCallback(()=>setAccountRevision(r=>r+1),[]);

  const [nodes, setNodes] = useState<Node[] | null>(null);
  const [selected, setSelected] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [testing,setTesting]=useState(false);
  const testAction=useRef(false),testCancelled=useRef(false);
  const [delays,setDelays]=useState<Record<number,DelayResult>>({});
  const [pending,setPending]=useState<Set<number>>(new Set());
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
  useEffect(()=>{if(state.connected&&state.selection!==null)setSelected(state.selection)},[state.connected,state.selection]);
  useEffect(()=>{setDelays({});setPending(new Set())},[nodes]);
  async function testNodes(ids:number[]){
    if(testAction.current||busy||securityResetting||state.holding||state.message)return;
    testAction.current=true;testCancelled.current=false;setTesting(true);setPending(new Set(ids));setError("");
    let unlisten:(()=>void)|undefined;
    try{
      unlisten=await listen<DelayResult[]>("node-delays",event=>{
        if(testCancelled.current){void invoke("cancel_node_probe").catch(()=>{});return;}
        setDelays(old=>({...old,...Object.fromEntries(event.payload.map(v=>[v.id,v]))}));
        setPending(old=>{const next=new Set(old);for(const v of event.payload)next.delete(v.id);return next});
      });
      if(!testCancelled.current)await invoke<boolean>("test_node_delays",{ids});
    }catch(e){setError(String(e));}
    finally{unlisten?.();setPending(new Set());setTesting(false);testAction.current=false;}
  }
  async function operation(action: () => Promise<void>) {
    if (busy) return;
    setBusy(true);setError("");
    try { await action(); setState(await invoke<Status>("status")); }
    catch(e) { setError(String(e)); try { setState(await invoke<Status>("status")); } catch { /* preserve last known state */ } }
    finally {setBusy(false);}
  }
  function applyReset(result:ResetResult) {
    setNodes(result.nodes);setSelected(result.nodes.length?0:null);setNodeError(result.node_error);onAccountChanged();
  }
  function applyLogin(result:LoginResult) {
    setPage("connection");
    setError("");
    setNodes(result.nodes);setSelected(result.nodes.length?0:null);setNodeError(result.node_error);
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
  return <main>
    <header><span className="brand">Litchi</span><span className="preview">Windows 预览</span>{nodes!==null&&<nav className="desktop-nav" aria-label="主导航"><button className="secondary compact" aria-current={page==="connection"?"page":undefined} onClick={()=>setPage("connection")}>连接</button><button className="secondary compact" aria-current={page==="commerce"?"page":undefined} onClick={()=>setPage("commerce")}>套餐与订单</button><button className="secondary compact" aria-current={page==="support"?"page":undefined} onClick={()=>setPage("support")}>帮助与工单</button><button className="secondary compact" aria-current={page==="benefits"?"page":undefined} onClick={()=>setPage("benefits")}>权益与邀请</button><button className="secondary compact" aria-current={page==="security"?"page":undefined} onClick={()=>setPage("security")}>账户与安全</button></nav>}</header>
    {restoring?<section className="login card" role="status">正在恢复登录…</section>:nodes === null ? <AuthPanel onLogin={applyLogin} onRestore={()=>void restore()} restoreFailed={restoreFailed}/> : <><section className="workspace" hidden={page!=="connection"}>
      <div className="card connection">
        <p className="eyebrow">{state.mode==="tun"?"TUN":"系统代理"}</p>
        <h1>{state.holding?"断网保护中":state.connected?"已连接":state.message?"连接异常":"未连接"}</h1>
        <div className="current-node"><span className="muted">当前节点</span><strong>{state.connected&&state.selection===null?"节点状态未确认":(state.connected?state.selection:selected)===0?("自动选择"+(state.connected&&state.auto_node!==null&&nodes.some(n=>n.id===state.auto_node)?" · "+nodes.find(n=>n.id===state.auto_node)?.name:"")):nodes.find(n=>n.id===(state.connected?state.selection:selected))?.name??"未选择"}</strong></div>
        <label>连接模式<select value={state.connected&&state.mode?state.mode:mode} disabled={busy||securityResetting||state.holding||!!state.message} onChange={e=>{
          const next=e.target.value as NetworkMode;
          if(state.connected) void operation(async()=>{await invoke("switch_network",{mode:next,killSwitch:state.kill_switch});setMode(next);});
          else setMode(next);
        }}>
          <option value="system">系统代理</option>
          <option value="tun" disabled={!state.tun_available}>TUN{state.tun_available?"":"（安全安装后可用）"}</option>
        </select></label>
        <label className="toggle-row" title={(state.mode??mode)==="system"?"仅保护使用系统代理的应用":"TUN 防泄漏保护"}><span>断网保护</span><input role="switch" type="checkbox" checked={state.connected?state.kill_switch:killSwitch} disabled={busy||securityResetting||state.holding||!!state.message} onChange={e=>{
          const enabled=e.target.checked;
          if(state.connected&&state.mode)void operation(async()=>{await invoke("switch_network",{mode:state.mode,killSwitch:enabled});setKillSwitch(enabled);});
          else setKillSwitch(enabled);
        }}/></label>
        <button disabled={busy || securityResetting || (testing&&!state.connected&&!state.holding&&!state.message) || (selected===null&&!state.connected&&!state.holding&&!state.message)} onClick={()=>void operation(async()=> {
          if(state.connected || state.holding || state.message) await invoke("disconnect");
          else await invoke("connect", {id:selected,mode,killSwitch});
        })}>{busy?"处理中…":state.connected?"断开连接":state.holding?"解除断网保护":state.message?"清理连接":"连接"}</button>
        {nodeError&&<div role="status">{nodeError}</div>}
        <button className="secondary" disabled={busy||testing||securityResetting||state.connected||state.holding||!!state.message} onClick={()=>void operation(async()=>{const updated=await invoke<Node[]>("refresh_nodes");const former=nodes.find(n=>n.id===selected);const matches=updated.filter(n=>n.name===former?.name&&n.protocol===former?.protocol);const unique=former&&nodes.filter(n=>n.name===former.name&&n.protocol===former.protocol).length===1&&matches.length===1;setNodes(updated);setSelected(updated.length?(unique?matches[0].id:0):null);setNodeError(null);})}>刷新节点</button>
        <button className="secondary" disabled={busy||testing||securityBusy||commerceBusy||supportBusy||benefitsBusy||state.connected||state.holding||!!state.message} onClick={()=>void operation(async()=>{const warning=await invoke<string|null>("logout");setNodes(null);setSelected(null);setSessionError(warning);})}>退出登录</button>
      </div>
      <div className="account-stack"><NodePicker nodes={nodes} selected={state.connected?state.selection:selected} disabled={busy||securityResetting||state.holding||!!state.message||(!state.connected&&testing)} testing={testing} results={delays} pending={pending} onChoose={id=>{if(state.connected)void operation(async()=>{await invoke("select_node",{id});setSelected(id)});else setSelected(id)}} onTest={ids=>void testNodes(ids)} onCancel={()=>{testCancelled.current=true;void invoke("cancel_node_probe").catch(e=>setError(String(e)))}}/><AccountPanel revision={accountRevision}/></div>
    </section><CommercePanel visible={page==="commerce"} onBusy={setCommerceBusy} onAccountChanged={onAccountChanged}/><SupportPanel visible={page==="support"} onBusy={setSupportBusy}/><BenefitsPanel visible={page==="benefits"} onBusy={setBenefitsBusy} onAccountChanged={onAccountChanged}/><SecurityPanel visible={page==="security"} networkBusy={busy||testing} onBusy={setSecurityBusy} onResetting={setSecurityResetting} onReset={applyReset}/><LoginNotice/></>}
    {(error || state.message) && <div role="alert" className="notice">{error || state.message}</div>}
    {sessionError&&<div role="status" className="notice">{sessionError}</div>}
  </main>;
}
createRoot(document.getElementById("root")!).render(<App/>);
