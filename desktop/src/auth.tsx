import {t} from "./i18n";
import {useEffect,useRef,useState,type FormEvent} from "react";
import {invoke} from "@tauri-apps/api/core";
type Guest={
  is_captcha:number;is_email_verify:number;is_invite_force:number;email_whitelist_suffix:number|string[];
  captcha_type:string;app_url:string|null;tos_url:string|null;
};
export type PanelFeatures={shop:boolean;invite:boolean;wallet:boolean;orders:boolean;traffic:boolean;tickets:boolean;gift_card:boolean;online_devices:boolean;telegram:boolean};
export type LoginResult={requires_two_factor:boolean;nodes:{id:number;name:string;protocol:string;tags?:string[]|null}[];node_error:string|null;session_error:string|null;features:PanelFeatures};
type Mode="login"|"register"|"forgot-password";
const titles={login:"登录",register:"注册", "forgot-password":"找回密码"};
export function AuthPanel({onLogin,onRestore,restoreFailed}:{onLogin:(result:LoginResult)=>void;onRestore:()=>void;restoreFailed:boolean}){
  const [mode,setMode]=useState<Mode>("login"),[guest,setGuest]=useState<Guest|null>(null),[loading,setLoading]=useState(true);
  const [email,setEmail]=useState(""),[password,setPassword]=useState(""),[confirm,setConfirm]=useState(""),[code,setCode]=useState(""),[invite,setInvite]=useState("");
  const [challenge,setChallenge]=useState(false),[twoFactor,setTwoFactor]=useState("");
  const [error,setError]=useState(""),[message,setMessage]=useState(""),[busy,setBusy]=useState(false),[cooldowns,setCooldowns]=useState<Record<string,number>>({}),[now,setNow]=useState(Date.now());
  const action=useRef(false);
  const normalizedEmail=email.trim().toLowerCase();
  const remaining=Math.max(0,Math.ceil(((cooldowns[normalizedEmail]??0)-now)/1000));
  const requiresCode=mode==="forgot-password"||(mode==="register"&&guest?.is_email_verify===1);
  const requiresCaptcha=guest?.is_captcha===1;
  const nativeBlocked=requiresCaptcha&&(mode==="login"||(mode==="register"&&!requiresCode));
  useEffect(()=>{void loadConfig();const timer=window.setInterval(()=>setNow(Date.now()),1000);return ()=>clearInterval(timer);},[]);
  async function loadConfig(){
    setLoading(true);setError("");
    try{setGuest(await invoke<Guest>("auth_config"));}
    catch(e){setGuest(null);setError(t("认证配置加载失败：")+String(e));}
    finally{setLoading(false);}
  }
  async function run(fn:()=>Promise<void>){
    if(action.current)return;
    action.current=true;setBusy(true);setError("");setMessage("");
    try{await fn();}catch(e){setError(String(e));}
    finally{action.current=false;setBusy(false);}
  }
  function choose(next:Mode){setShowPassword(false);setMode(next);setPassword("");setConfirm("");setCode("");setInvite("");setError("");setMessage("");}
  async function sendCode(){
    if(!guest||remaining>0||requiresCaptcha)return;
    if(!/^\S+@\S+\.\S+$/.test(email.trim())){setError(t("请输入有效邮箱"));return;}
    await run(async()=>{await invoke("send_email_code",{email:email.trim()});
      setCooldowns(old=>({...old,[normalizedEmail]:Date.now()+60000}));setNow(Date.now());setMessage(t("验证码已发送，请查收邮件。"));
    });
  }
  async function submit(e:FormEvent){
    e.preventDefault();
    if(!guest||busy||nativeBlocked||loading)return;
    if(mode!=="login"){
      if(Array.from(password).length<8||new TextEncoder().encode(password).length>128){setError(t("密码至少8个字符，且不超过128字节"));return;}
      if(password!==confirm){setError(t("两次输入的密码不一致"));return;}
      if(requiresCode&&!/^\d{6}$/.test(code.trim())){setError(t("请输入6位邮箱验证码"));return;}
    }
    await run(async()=>{
      if(mode==="login"){
        const result=await invoke<LoginResult>("login",{email:email.trim(),password});
        setPassword("");
        if(result.requires_two_factor)setChallenge(true);else onLogin(result);
      }else if(mode==="register"){
        const result=await invoke<LoginResult>("register_account",{email:email.trim(),password,emailCode:requiresCode?code.trim():null,inviteCode:invite.trim()||null});
        setPassword("");setConfirm("");setCode("");onLogin(result);
      }else{
        await invoke("reset_password",{email:email.trim(),password,emailCode:code.trim()});
        choose("login");setMessage(t("密码已重置，请使用新密码登录。"));
      }
    });
  }
  const [showPassword,setShowPassword]=useState(false);
  return <section className="login card auth-card">
    <h1>{challenge?t("二次验证"):t(titles[mode])}</h1>
    {restoreFailed&&!challenge&&<button className="secondary" disabled={busy} onClick={onRestore}>{t("重试恢复登录")}</button>}
    {!guest&&!challenge&&<div role="status">{loading?t("正在读取认证配置…"):<button className="secondary" disabled={busy} onClick={()=>void loadConfig()}>{t("重试读取配置")}</button>}</div>}
    {challenge?<form onSubmit={e=>{e.preventDefault();void run(async()=>{const result=await invoke<LoginResult>("login_two_factor",{code:twoFactor.trim()});setTwoFactor("");onLogin(result);});}}>
      <label>{t("验证码或恢复码")}<input value={twoFactor} onChange={e=>setTwoFactor(e.target.value)} autoComplete="one-time-code" required disabled={busy}/></label>
      <button type="submit" disabled={busy}>{busy?t("验证中…"):t("验证")}</button>
      <button className="secondary" type="button" disabled={busy} onClick={()=>void run(async()=>{const warning=await invoke<string|null>("logout");setChallenge(false);setTwoFactor("");setMessage(warning??"");await loadConfig();})}>{t("返回登录")}</button>
    </form>:<form onSubmit={submit}>
      <label>{t("邮箱")}<input type="email" value={email} autoComplete="username" onChange={e=>{setEmail(e.target.value);setCode("");}} required disabled={busy}/></label>
      {mode!=="register"&&requiresCode&&<label>{t("邮箱验证码")}<div className="auth-code-row"><input value={code} onChange={e=>setCode(e.target.value)} inputMode="numeric" autoComplete="one-time-code" maxLength={6} pattern="[0-9]{6}" required disabled={busy}/><button type="button" className="secondary compact" disabled={!guest||loading||busy||remaining>0||requiresCaptcha} onClick={()=>void sendCode()}>{remaining>0?remaining+t("秒后重发"):t("发送验证码")}</button></div></label>}
      <label>{mode==="forgot-password"?t("新密码"):t("密码")}<div className="password-field"><input type={showPassword?"text":"password"} value={password} autoComplete={mode==="login"?"current-password":"new-password"} onChange={e=>setPassword(e.target.value)} required disabled={busy}/><button type="button" className="text-link" aria-label={showPassword?t("隐藏密码"):t("显示密码")} onClick={()=>setShowPassword(v=>!v)}>{showPassword?t("隐藏密码"):t("显示密码")}</button></div></label>
      {mode!=="login"&&<label>{t("确认密码")}<input type="password" value={confirm} autoComplete="new-password" onChange={e=>setConfirm(e.target.value)} required disabled={busy}/></label>}
      {mode==="register"&&guest&&<><label>{t("邀请码")}{guest.is_invite_force===1?" *":t("（选填）")}<input value={invite} onChange={e=>setInvite(e.target.value)} required={guest.is_invite_force===1} autoComplete="off" maxLength={32} disabled={busy}/></label>
        {Array.isArray(guest.email_whitelist_suffix)&&<p className="muted">{t("可注册邮箱后缀：")}{guest.email_whitelist_suffix.join("、")}</p>}
        {guest.tos_url&&<button className="secondary" type="button" disabled={busy} onClick={()=>void run(()=>invoke("open_auth_page",{page:"terms"}))}>{t("服务条款")}</button>}</>}
      {mode==="register"&&requiresCode&&<label>{t("邮箱验证码")}<div className="auth-code-row"><input value={code} onChange={e=>setCode(e.target.value)} inputMode="numeric" autoComplete="one-time-code" maxLength={6} pattern="[0-9]{6}" required disabled={busy}/><button type="button" className="secondary compact" disabled={!guest||loading||busy||remaining>0||requiresCaptcha} onClick={()=>void sendCode()}>{remaining>0?remaining+t("秒后重发"):t("发送验证码")}</button></div></label>}
      {requiresCaptcha&&<div className="auth-captcha-notice"><p role="alert">{t("后端已开启人机验证。此预览暂不能在桌面完成该验证。")}</p>
        {guest.app_url&&<button type="button" className="secondary" disabled={busy} onClick={()=>void run(()=>invoke("open_auth_page",{page:mode}))}>{t("前往官网")}{t(titles[mode])}</button>}</div>}
      {mode==="login"&&<button className="text-link auth-forgot" type="button" disabled={busy} onClick={()=>choose("forgot-password")}>{t("找回密码")}?</button>}
      <button type="submit" disabled={!guest||busy||loading||nativeBlocked}>{busy?t("处理中…"):mode==="login"?t("登录"):mode==="register"?t("创建账户"):t("重置密码")}</button>
      <div className="auth-actions">{mode==="login"?<button className="text-link" type="button" disabled={busy} onClick={()=>choose("register")}>{t("没有账户？")} {t("注册")}</button>:<><button className="secondary" type="button" disabled={busy} onClick={()=>choose("login")}>{t("返回登录")}</button>{mode!=="register"&&<button className="secondary" type="button" disabled={busy} onClick={()=>choose("register")}>{t("注册")}</button>}{mode!=="forgot-password"&&<button className="secondary" type="button" disabled={busy} onClick={()=>choose("forgot-password")}>{t("找回密码")}</button>}</>}</div>
    </form>}
    {error&&<p className="inline-error" role="alert">{t(error)}</p>}{message&&<p role="status" className="commerce-notice">{t(message)}</p>}
  </section>;
}
