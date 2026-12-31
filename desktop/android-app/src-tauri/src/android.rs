use litchi_native::{
    commerce::{Checkout, Coupon, Order, PaymentMethod},
    core::{DelayResult, RuntimeCounters}, exit_info::{self, ExitInfo},
    panel::{AccountSummary, Catalog, GuestConfig, Panel, PanelFeatures, classify_panel_auth_error},
    profile::{DnsMode, Node, ProxyMode},
    settings::{LanguagePreference, NetworkMode, Preferences, ThemeMode},
    support::{Notice, NoticePage, Ticket, TicketUpload},
    telegram::TelegramStatus,
    traffic::TrafficMeter,
};
use litchi_android_bridge::{AndroidBridge, VpnStatus};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::{Instant, Duration, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Emitter, Manager, State};

type Shared = Arc<Mutex<Session>>;
struct Active {
    started: Instant,
    port: u16,
    controller: u16,
    secret: String,
}
impl Active {
    fn endpoint(&self, path: &str) -> String { format!("http://127.0.0.1:{}{path}", self.controller) }
    fn client(&self) -> Result<reqwest::blocking::Client, String> {
        reqwest::blocking::Client::builder().no_proxy().timeout(Duration::from_secs(3)).build()
            .map_err(|_| "无法连接本地核心".into())
    }
    fn read<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T,String> {
        self.client()?.get(self.endpoint(path)).bearer_auth(&self.secret).send()
            .map_err(|_| "读取本地核心失败")?.error_for_status().map_err(|_| "读取本地核心失败")?
            .json().map_err(|_| "本地核心返回格式错误".into())
    }
    fn control(&self, method: reqwest::Method, path: &str, payload: Option<Value>) -> Result<(),String> {
        let mut request = self.client()?.request(method, self.endpoint(path)).bearer_auth(&self.secret);
        if let Some(value) = payload { request = request.json(&value); }
        if !request.send().is_ok_and(|r| r.status() == reqwest::StatusCode::NO_CONTENT) {
            return Err("核心操作未获确认".into());
        }
        Ok(())
    }
    fn selection(&self, tag: &str) -> Result<usize,String> {
        #[derive(Deserialize)] struct Selector { now: String }
        let r: Selector = self.read(&format!("/proxies/{tag}"))?;
        if r.now == "auto" { return Ok(0); }
        r.now.strip_prefix("node-").and_then(|s| s.parse().ok()).ok_or("核心返回未知节点".into())
    }
    fn mode(&self) -> Result<ProxyMode,String> {
        #[derive(Deserialize)] struct Config { mode: String }
        ProxyMode::from_core(&self.read::<Config>("/configs")?.mode)
    }
}
struct Session {
    app: AppHandle,
    dir: PathBuf,
    panel: Option<Panel>,
    guest_panel: Option<Panel>,
    nodes: Vec<Node>,
    selection: Option<usize>,
    preferences: Preferences,
    active: Option<Active>,
    traffic: TrafficMeter,
    revision: u64,
    network_revision: u64,
    exit: Option<(u64, usize, Option<usize>, ProxyMode, bool, Option<String>, Instant)>,
    invalid: Option<String>,
    issue: Option<String>,
    probe: Option<Arc<AtomicBool>>,
    panel_ops: usize,
}
impl Session {
    fn bridge(&self) -> tauri::State<'_, AndroidBridge<tauri::Wry>> { self.app.state() }
    fn vpn(&self) -> Result<VpnStatus,String> { self.bridge().status() }
    fn replace_nodes(&mut self, nodes: Vec<Node>) {
        self.selection = self.preferences.selected_id(&nodes);
        self.nodes = nodes;
    }
    fn revise(&mut self) {
        self.revision = self.revision.wrapping_add(1); self.exit = None;
    }
    fn stop(&mut self) -> Result<(),String> {
        if let Some(probe)=&self.probe {probe.store(true, Ordering::Relaxed);}
        let observed = self.bridge().stop()?;
        if observed.state != "stopped" { return Err("VPN 断开未获确认".into()); }
        self.active = None;
        self.traffic = TrafficMeter::default();
        self.issue = None;
        self.revise();
        Ok(())
    }
    fn invalidated(&mut self, reason: &str) {
        self.invalid = Some(reason.into());
        self.nodes.clear(); self.selection = None; self.panel = None;
        if let Some(probe) = &self.probe { probe.store(true, Ordering::Relaxed); }
        if let Err(error) = self.stop() { self.issue = Some(error); }
        if let Err(error) = self.bridge().clear_session() { self.issue = Some(error); }
    }
    fn ensure_idle(&self) -> Result<(), String> {
        if self.probe.is_some() { return Err("请先停止测速".into()); }
        let vpn = self.vpn()?;
        if vpn.state != "stopped" && vpn.state != "error" { return Err("请先断开连接".into()); }
        Ok(())
    }
    fn save(&self) -> Result<(),String> { self.preferences.save(&self.dir) }
    fn finish_login(&mut self, panel: Panel) -> Result<LoginResult,String> {
        let (nodes, node_error) = match panel.nodes() {
            Ok(nodes) => (nodes,None),
            Err(error) => {
                if let Some(reason) = classify_panel_auth_error(&error) {
                    self.invalidated(reason.message()); return Err(error);
                }
                (vec![], Some(error))
            }
        };
        let features = panel.features();
        let session_error = panel.saved_session().and_then(|v| self.bridge().save_session(&v)).err();
        self.invalid = None;
        self.replace_nodes(nodes.clone());
        self.panel = Some(panel);
        self.guest_panel = None;
        Ok(LoginResult { nodes, node_error, session_error, features, requires_two_factor:false })
    }
}
#[derive(Serialize)]
struct LoginResult {
    features: PanelFeatures,
    requires_two_factor: bool,
    nodes: Vec<Node>,
    node_error: Option<String>,
    session_error: Option<String>,
}
#[derive(Serialize)]
struct NodeRefreshResult { nodes:Vec<Node>, node_error:Option<String> }

fn signed_panel() -> Result<Panel,String> {
    let url = option_env!("LITCHI_CONFIG_URL").unwrap_or("");
    let key = option_env!("LITCHI_SIGNING_PUBLIC_KEY").unwrap_or("");
    let previous = option_env!("LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY").unwrap_or("");
    if url.is_empty() || key.is_empty() { return Err("此预览缺少已签名的面板配置".into()); }
    Panel::fetch_signed(url, &[key, previous])
}
fn has_entitlement(account: &AccountSummary) -> Result<bool,String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| "设备时间无效")?.as_secs() as i64;
    Ok(!account.banned && account.plan_id.is_some() && account.quota_bytes > 0 &&
        account.uploaded_bytes.saturating_add(account.downloaded_bytes) < account.quota_bytes &&
        account.expired_at.is_none_or(|at| at > now))
}
async fn blocking<T:Send+'static>(shared:Shared, op: impl FnOnce(&mut Session)->Result<T,String>+Send+'static) -> Result<T,String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut s=shared.lock().map_err(|_| "应用状态损坏，请重启")?;
        op(&mut s)
    }).await.map_err(|_|"本地操作失败")?
}
async fn read_panel<T: Send + 'static>(state: Shared, op: impl FnOnce(Panel) -> Result<T,String> + Send + 'static) -> Result<T,String> {
    tauri::async_runtime::spawn_blocking(move || {
        let panel = {
            let mut s=state.lock().map_err(|_|"应用状态损坏")?;
            let panel=s.panel.clone().ok_or("请先登录")?;
            s.panel_ops+=1; panel
        };
        let result=op(panel.clone());
        let mut s=state.lock().map_err(|_|"应用状态损坏")?;
        s.panel_ops-=1;
        if !s.panel.as_ref().is_some_and(|v| v.same_session(&panel)) { return Err("会话已切换，请核对操作结果".into()); }
        if let Err(error)=&result {
            if let Some(reason)=classify_panel_auth_error(error) { s.invalidated(reason.message()); }
        }
        result
    }).await.map_err(|_|"本地任务执行失败")?
}
#[tauri::command]
async fn restore_session(state:State<'_,Shared>) -> Result<Option<LoginResult>,String> {
    blocking(state.inner().clone(), |s| {
        if let Some(panel)=s.panel.clone() {
            // A recreated WebView must rehydrate this process-owned live session,
            // not disconnect its background VPN or reveal subscription credentials.
            panel.saved_session()?;
            if let Err(error)=panel.check_session() {
                if let Some(reason)=classify_panel_auth_error(&error){s.invalidated(reason.message());}
                return Err(error);
            }
            return Ok(Some(LoginResult { features:panel.features(), requires_two_factor:false,
                nodes:s.nodes.clone(), node_error:None, session_error:None }));
        }
        // An orphaned service without process-owned control data cannot be adopted.
        s.stop()?;
        let Some(saved)=s.bridge().load_session()? else {return Ok(None)};
        let mut panel=signed_panel()?;
        match panel.restore_session(saved) {
            Ok(true)=>s.finish_login(panel).map(Some),
            Ok(false)=>{s.bridge().clear_session()?; Err("保存的会话已失效，请重新登录".into())}
            Err(e)=>{if let Some(reason)=classify_panel_auth_error(&e) {s.invalidated(reason.message());} Err(e)}
        }
    }).await
}
#[tauri::command]
async fn auth_config(state:State<'_,Shared>) -> Result<GuestConfig,String> {
    blocking(state.inner().clone(), |s| {let mut p=signed_panel()?;let config=p.guest_config()?;s.guest_panel=Some(p);Ok(config)}).await
}
#[tauri::command]
async fn send_email_code(state:State<'_,Shared>,email:String)->Result<(),String>{
    blocking(state.inner().clone(),move|s|s.guest_panel.as_ref().ok_or("请先加载认证配置")?.send_email_code(&email)).await
}
#[tauri::command]
async fn register_account(state:State<'_,Shared>,email:String,password:String,email_code:Option<String>,invite_code:Option<String>)->Result<LoginResult,String>{
    blocking(state.inner().clone(),move|s|{
        s.ensure_idle()?;s.bridge().clear_session()?;
        let mut panel=s.guest_panel.clone().ok_or("请先加载认证配置")?;
        panel.register(&email,&password,email_code.as_deref(),invite_code.as_deref())?;
        s.finish_login(panel)
    }).await
}
#[tauri::command]
async fn reset_password(state:State<'_,Shared>,email:String,password:String,email_code:String)->Result<(),String>{
    blocking(state.inner().clone(), move|s|s.guest_panel.as_ref().ok_or("请先加载认证配置")?.reset_password(&email,&password,&email_code)).await
}
#[tauri::command]
async fn open_auth_page(state:State<'_,Shared>,page:String)->Result<(),String>{
    blocking(state.inner().clone(), move|s|{let mut p=s.guest_panel.clone().ok_or("请先加载认证配置")?;let url=p.guest_config()?.official_page(&page)?;s.bridge().open_https(&url)}).await
}
#[tauri::command]
async fn login(state:State<'_,Shared>,email:String,password:String)->Result<LoginResult,String>{
    blocking(state.inner().clone(),move|s|{
        s.ensure_idle()?; s.bridge().clear_session()?;
        let mut panel=signed_panel()?;
        if panel.login(&email,&password)? {
            let features=panel.features();s.replace_nodes(vec![]);s.panel=Some(panel);
            return Ok(LoginResult{features,requires_two_factor:true,nodes:vec![],node_error:None,session_error:None});
        }
        s.finish_login(panel)
    }).await
}
#[tauri::command]
async fn login_two_factor(state:State<'_,Shared>,code:String)->Result<LoginResult,String>{
    blocking(state.inner().clone(),move|s|{
        let mut panel=s.panel.clone().ok_or("请重新登录")?;
        panel.login_two_factor(&code)?;s.finish_login(panel)
    }).await
}
#[tauri::command]
async fn refresh_nodes(state:State<'_,Shared>)->Result<NodeRefreshResult,String>{
    blocking(state.inner().clone(),|s|{
        s.ensure_idle()?;
        let panel=s.panel.clone().ok_or("请先登录")?;
        let result: Result<NodeRefreshResult,String>=(||{
            if !has_entitlement(&panel.account()?)? {
                return Ok(NodeRefreshResult{nodes:vec![],node_error:Some("当前订阅不可用，请检查套餐及剩余流量".into())});
            }
            Ok(NodeRefreshResult{nodes:panel.nodes()?,node_error:None})
        })();
        match result {
            Ok(r)=>{s.replace_nodes(r.nodes.clone());Ok(r)}
            Err(e)=>{if let Some(reason)=classify_panel_auth_error(&e){s.invalidated(reason.message());} Err(e)}
        }
    }).await
}
#[tauri::command]
async fn logout(state:State<'_,Shared>)->Result<Option<String>,String>{
    blocking(state.inner().clone(),|s|{
        if s.panel_ops>0 || s.probe.is_some(){return Err("请等待当前账户请求或测速结束".into());}
        s.stop()?;s.bridge().clear_session()?;
        let panel=s.panel.take();s.replace_nodes(vec![]);s.guest_panel=None;s.invalid=None;
        Ok(panel.and_then(|p|p.revoke_current().err()).filter(|e|classify_panel_auth_error(e).is_none()).map(|e|format!("已退出本机登录，但服务端会话撤销未确认：{e}")))
    }).await
}

#[tauri::command]
async fn check_session(state: State<'_, Shared>) -> Result<(), String> {
    read_panel(state.inner().clone(), |panel| panel.check_session()).await
}

#[tauri::command]
async fn catalog(state: State<'_, Shared>) -> Result<Catalog, String> {
    read_panel(state.inner().clone(), |panel| panel.catalog()).await
}
#[tauri::command]
async fn orders(state: State<'_, Shared>) -> Result<Vec<Order>, String> {
    read_panel(state.inner().clone(), |p| p.orders()).await
}
#[tauri::command]
async fn order_detail(state: State<'_, Shared>, trade_no: String) -> Result<Order, String> {
    read_panel(state.inner().clone(), move |p| p.order_detail(&trade_no)).await
}
#[tauri::command]
async fn payment_methods(state: State<'_, Shared>) -> Result<Vec<PaymentMethod>, String> {
    read_panel(state.inner().clone(), |p| p.payment_methods()).await
}
#[tauri::command]
async fn check_coupon(
    state: State<'_, Shared>,
    code: String,
    plan_id: i64,
    period: String,
) -> Result<Coupon, String> {
    read_panel(state.inner().clone(), move |p| {
        p.coupon(&code, plan_id, &period)
    })
    .await
}
#[tauri::command]
async fn create_order(
    state: State<'_, Shared>,
    plan_id: i64,
    period: String,
    coupon_code: Option<String>,
    expected_price: i64,
) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| {
        p.create_order(plan_id, &period, coupon_code.as_deref(), expected_price)
    })
    .await
}
#[tauri::command]
async fn create_topup(state: State<'_, Shared>, amount_cents: i64) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| p.topup(amount_cents)).await
}
#[tauri::command]
async fn cancel_order(state: State<'_, Shared>, trade_no: String) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.cancel_order(&trade_no)).await
}

#[tauri::command]
async fn telegram_status(state: State<'_, Shared>) -> Result<TelegramStatus, String> {
    read_panel(state.inner().clone(), |p| p.telegram_status()).await
}

#[tauri::command]
async fn account_reminders(
    state: State<'_, Shared>,
) -> Result<litchi_native::security::Reminders, String> {
    read_panel(state.inner().clone(), |p| p.reminders()).await
}
#[tauri::command]
async fn update_reminder(
    state: State<'_, Shared>,
    field: String,
    enabled: bool,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.update_reminder(&field, enabled)
    })
    .await
}
#[tauri::command]
async fn account_sessions(
    state: State<'_, Shared>,
) -> Result<Vec<litchi_native::security::AccountSession>, String> {
    read_panel(state.inner().clone(), |p| p.sessions()).await
}
#[tauri::command]
async fn revoke_other_session(state: State<'_, Shared>, id: String) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.revoke_other_session(&id)).await
}
#[tauri::command]
async fn change_password(
    state: State<'_, Shared>,
    old: String,
    new_password: String,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.change_password(&old, &new_password)
    })
    .await
}
#[tauri::command]
async fn traffic_records(
    state: State<'_, Shared>,
) -> Result<Vec<litchi_native::security::TrafficRecord>, String> {
    read_panel(state.inner().clone(), |p| p.traffic_records()).await
}
#[tauri::command]
async fn gift_check(
    state: State<'_, Shared>,
    raw: String,
) -> Result<litchi_native::benefits::GiftPreview, String> {
    read_panel(state.inner().clone(), move |p| p.gift_check(&raw)).await
}
#[tauri::command]
async fn gift_redeem(
    state: State<'_, Shared>,
    raw: String,
) -> Result<litchi_native::benefits::GiftReceipt, String> {
    read_panel(state.inner().clone(), move |p| p.gift_redeem(&raw)).await
}
#[tauri::command]
async fn invite_info(
    state: State<'_, Shared>,
) -> Result<litchi_native::benefits::InviteInfo, String> {
    read_panel(state.inner().clone(), move |p| p.invite_info()).await
}
#[tauri::command]
async fn invite_config(
    state: State<'_, Shared>,
) -> Result<litchi_native::benefits::InviteConfig, String> {
    read_panel(state.inner().clone(), move |p| p.invite_config()).await
}
#[tauri::command]
async fn invite_link(state: State<'_, Shared>, code: String) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| p.invite_link(&code)).await
}
#[tauri::command]
async fn invite_create(state: State<'_, Shared>) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.invite_create()).await
}
#[tauri::command]
async fn commission_details(
    state: State<'_, Shared>,
    page: i64,
) -> Result<litchi_native::benefits::CommissionPage, String> {
    read_panel(state.inner().clone(), move |p| p.commission_details(page)).await
}
#[tauri::command]
async fn transfer_commission(state: State<'_, Shared>, amount: i64) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.transfer_commission(amount)
    })
    .await
}
#[tauri::command]
async fn request_withdrawal(
    state: State<'_, Shared>,
    method: String,
    account: String,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.request_withdrawal(&method, &account)
    })
    .await
}
#[tauri::command]
async fn tickets(state: State<'_, Shared>) -> Result<Vec<Ticket>, String> {
    read_panel(state.inner().clone(), |p| p.tickets()).await
}
#[tauri::command]
async fn ticket_detail(state: State<'_, Shared>, id: i64) -> Result<Ticket, String> {
    read_panel(state.inner().clone(), move |p| p.ticket(id)).await
}
#[tauri::command]
async fn ticket_image_enabled(state: State<'_, Shared>) -> Result<bool, String> {
    read_panel(state.inner().clone(), |p| p.ticket_image_enabled()).await
}
#[tauri::command]
async fn upload_ticket_image(
    state: State<'_, Shared>,
    encoded: String,
) -> Result<TicketUpload, String> {
    read_panel(state.inner().clone(), move |p| {
        p.upload_ticket_image_encoded(&encoded)
    })
    .await
}
#[tauri::command]
async fn ticket_image(state: State<'_, Shared>, path: String) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| p.ticket_image(&path)).await
}
#[tauri::command]
async fn create_ticket(
    state: State<'_, Shared>,
    subject: String,
    level: i16,
    message: String,
    images: Vec<String>,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.create_ticket(&subject, level, &message, &images)
    })
    .await
}
#[tauri::command]
async fn reply_ticket(
    state: State<'_, Shared>,
    id: i64,
    message: String,
    images: Vec<String>,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.reply_ticket(id, &message, &images)
    })
    .await
}
#[tauri::command]
async fn close_ticket(state: State<'_, Shared>, id: i64) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.close_ticket(id)).await
}
#[tauri::command]
async fn notices(state: State<'_, Shared>, page: i64) -> Result<NoticePage, String> {
    read_panel(state.inner().clone(), move |p| p.notices(page)).await
}
#[tauri::command]
async fn popup_notice(state: State<'_, Shared>) -> Result<Option<Notice>, String> {
    read_panel(state.inner().clone(), |p| p.popup_notice()).await
}

#[tauri::command]
async fn account(state: State<'_,Shared>) -> Result<AccountSummary,String> {
    read_panel(state.inner().clone(), |panel| panel.account()).await
}
#[tauri::command]
async fn checkout_order(state: State<'_,Shared>, app:AppHandle, trade_no:String, method:Option<i64>, expected_payable:i64)->Result<Checkout,String>{
    let result=read_panel(state.inner().clone(),move|p|p.checkout(&trade_no,method,expected_payable)).await?;
    if let Checkout::Redirect{url}=&result {
        let app=app.clone();let url=url.clone();
        tauri::async_runtime::spawn_blocking(move||app.state::<AndroidBridge<tauri::Wry>>().open_https(&url))
            .await.map_err(|_|"支付链接已生成，但打开浏览器任务失败")??;
    }
    Ok(result)
}
#[tauri::command]
async fn open_support_link(app:AppHandle,url:String)->Result<(),String>{
    tauri::async_runtime::spawn_blocking(move||app.state::<AndroidBridge<tauri::Wry>>().open_https(&url)).await.map_err(|_|"打开链接失败")?
}
#[tauri::command]
async fn open_telegram(state:State<'_,Shared>,app:AppHandle)->Result<(),String>{
    let username=read_panel(state.inner().clone(),|p|p.telegram_bot_username()).await?;
    open_support_link(app,format!("https://t.me/{username}")).await
}
#[tauri::command]
async fn copy_telegram_bind(state:State<'_,Shared>,app:AppHandle)->Result<(),String>{
    let command=read_panel(state.inner().clone(),|p|p.telegram_bind_command()).await?;
    tauri::async_runtime::spawn_blocking(move||app.state::<AndroidBridge<tauri::Wry>>().copy_text(&command)).await.map_err(|_|"复制失败")?
}
#[tauri::command]
async fn reset_subscription(state:State<'_,Shared>)->Result<Value,String>{
    blocking(state.inner().clone(),|s|{
        if s.probe.is_some() || s.panel_ops>0 {return Err("请等待其他操作结束".into());}
        let panel=s.panel.clone().ok_or("请先登录")?;
        s.stop()?;
        s.replace_nodes(vec![]);
        let result=panel.reset_subscription();
        if let Some(reason)=result.as_ref().err().and_then(|e|classify_panel_auth_error(e)){
            s.invalidated(reason.message());return Err(reason.message().into());
        }
        let confirmed=result.is_ok();let reset_error=result.err();
        let node_error=match panel.nodes(){
            Ok(nodes)=>{s.replace_nodes(nodes);None},
            Err(e)=>{if let Some(reason)=classify_panel_auth_error(&e){s.invalidated(reason.message());return Err(e);} Some(e)}
        };
        Ok(json!({"confirmed":confirmed,"nodes":s.nodes,"reset_error":reset_error,"node_error":node_error}))
    }).await
}
#[tauri::command]
async fn select_node(state:State<'_,Shared>,id:usize)->Result<(),String>{
    blocking(state.inner().clone(),move|s|{
        if s.probe.is_some() {return Err("请先停止测速".into());}
        let mut prefs=s.preferences.clone();
        prefs.select(&s.nodes,id)?;
        if let Some(a)=&s.active {
            a.control(reqwest::Method::PUT,"/proxies/proxy",Some(json!({"name":if id==0 {"auto".into()} else {format!("node-{id}")}})))?;
            if a.selection("proxy")? != id { return Err("节点切换未获确认".into());}
            // Verify and remember the selection before closing stale connections.
            let closed=a.control(reqwest::Method::DELETE,"/connections",None);
            s.selection=Some(id);s.preferences=prefs;s.revise();s.save()?;
            closed?;
        }else {s.selection=Some(id);s.preferences=prefs;s.save()?;}
        Ok(())
    }).await
}
#[tauri::command]
async fn set_routing_mode(state:State<'_,Shared>,mode:ProxyMode)->Result<(),String>{
    blocking(state.inner().clone(),move|s|{
        if s.probe.is_some(){return Err("请先停止测速".into());}
        if let Some(a)=&s.active{
            let old=a.mode()?;
            a.control(reqwest::Method::PATCH,"/configs",Some(json!({"mode":mode.as_str()})))?;
            if a.mode()?!=mode{return Err("代理模式切换未获确认".into());}
            let closed=if old!=mode{a.control(reqwest::Method::DELETE,"/connections",None)}else{Ok(())};
            s.preferences.proxy_mode=mode;s.revise();s.save()?;closed?;
        }else{s.preferences.proxy_mode=mode;s.save()?;}
        Ok(())
    }).await
}
#[tauri::command]
async fn set_dns_mode(state:State<'_,Shared>,mode:DnsMode)->Result<(),String>{
    blocking(state.inner().clone(),move|s|{
        // A libbox rebuild can replace Android's TUN descriptor; until a
        // no-leak replacement is validated on-device, require a disconnect.
        s.ensure_idle()?;s.preferences.dns_mode=mode;s.save()
    }).await
}
#[tauri::command]
async fn set_theme(state:State<'_,Shared>,theme:ThemeMode)->Result<(),String>{
    blocking(state.inner().clone(),move|s|{s.preferences.theme=theme;s.save()}).await
}
#[tauri::command]
async fn set_language(state:State<'_,Shared>,language:LanguagePreference)->Result<(),String>{
    blocking(state.inner().clone(),move|s|{s.preferences.language=language;s.save()}).await
}
#[tauri::command]
async fn connect(state:State<'_,Shared>)->Result<(),String>{
    blocking(state.inner().clone(),|s|{
        s.ensure_idle()?;
        let panel=s.panel.clone().ok_or("请先登录")?;
        let account=match panel.account(){
            Ok(a)=>a,Err(e)=>{if let Some(reason)=classify_panel_auth_error(&e){s.invalidated(reason.message());} return Err(e);}
        };
        if !has_entitlement(&account)? {return Err("当前订阅不可用，请检查套餐及剩余流量".into());}
        let selected=s.selection.ok_or("请先选择节点")?;
        let [port,controller,_]=litchi_native::core::free_ports().map_err(|_|"无法分配本地端口")?;
        let secret=format!("{:032x}{:032x}",rand::random::<u128>(),rand::random::<u128>());
        let cfg=litchi_android_bridge::profile::build(&s.dir,&s.nodes,selected,port,controller,&secret,s.preferences.proxy_mode,s.preferences.dns_mode,None)?;
        let encoded=serde_json::to_string(&cfg).map_err(|_|"配置编码失败")?;
        if !s.bridge().prepare()? {return Err("未授予 Android VPN 权限".into());}
        let a=Active{started:Instant::now(),port,controller,secret};
        // Preserve enough state to inspect ambiguous startup. Do not claim
        // connected until the VPN interface and authenticated controller respond.
        s.active=Some(a);
        s.revise();
        let started=s.bridge().start(&encoded);
        match started {
            Ok(v) if v.state=="running"=>{},
            Ok(_)=>{s.issue=Some("VPN 启动未获确认".into());return Err("VPN 启动未获确认".into());},
            Err(e)=>{s.issue=Some(e.clone());return Err(e);}
        }
        let confirmed=s.active.as_ref().ok_or("本地核心状态丢失")?.selection("proxy")?;
        if confirmed!=selected {
            s.issue=Some("核心节点未获确认".into());
            return Err("核心节点未获确认，请断开重试".into());
        }
        s.traffic=TrafficMeter::default();
        s.issue=None;Ok(())
    }).await
}
#[tauri::command]
async fn disconnect(state:State<'_,Shared>)->Result<(),String>{
    blocking(state.inner().clone(),|s|s.stop()).await
}
#[tauri::command]
async fn status(state:State<'_,Shared>)->Result<Value,String>{
    blocking(state.inner().clone(),|s|{
        let vpn=s.vpn()?;
        if s.network_revision != vpn.network_revision {s.network_revision=vpn.network_revision;s.revise();}
        if vpn.state=="stopped" || vpn.state=="error" {
            if s.active.take().is_some(){s.revise();s.traffic=TrafficMeter::default();}
            if vpn.state=="stopped" {s.issue=None;}
        }
        let running=vpn.state=="running";
        let mut routing=None;let mut selected=s.selection;let mut auto=None;
        let mut connected=false;let mut port=None;let mut duration=None;
        if running {
            if let Some(a)=&s.active {
                match (a.selection("proxy"),a.mode()) {
                    (Ok(id),Ok(mode))=>{
                        connected=true;
                        if s.issue.as_deref()==Some("VPN 已启动，但核心状态未获确认"){s.issue=None;}
                        if id==0 {auto=a.selection("auto").ok().filter(|n|*n>0);}
                        selected=Some(id);routing=Some(mode);port=Some(a.port);duration=Some(a.started.elapsed().as_secs());
                        match a.read::<RuntimeCounters>("/connections"){
                            Ok(c)=>s.traffic.observe(Instant::now(),c),Err(_)=>s.traffic.unavailable(),
                        }
                    }
                    _=>{s.issue=Some("VPN 已启动，但核心状态未获确认".into());},
                }
            }else{s.issue=Some("VPN 状态未由当前会话确认，请断开".into());}
        }
        if s.exit.as_ref().is_some_and(|(revision,id,actual,mode,_,_,at)| *revision!=s.revision ||
            Some(*id)!=selected || *actual!=auto || Some(*mode)!=routing || at.elapsed()>Duration::from_secs(150)) {s.exit=None;}
        let verified=s.exit.as_ref().map(|(_,_,_,_,ok,_,_)|*ok).filter(|_|connected);
        let probe_error=s.exit.as_ref().and_then(|(_,_,_,_,_,e,_)|e.clone()).filter(|_|connected);
        let issue=vpn.error.or_else(|| s.issue.clone());
        Ok(json!({
            "platform":"android","session_invalid":s.invalid,"connected":connected,
            "preparing_tun":vpn.state=="starting","preparation_cancelled":false,
            "installing_update":false,"exit_revision":s.revision,"protection_confirmed":false,
            "exit_verified":verified,"exit_probe_error":probe_error,"selection":selected,"auto_node":auto,
            "preferences":s.preferences,"routing_mode":routing,
            "settings_warning":if running && !vpn.notifications_enabled {Some("系统通知未启用；可在客户端或系统 VPN 设置中断开")}else{None},
            "traffic":if connected{s.traffic.latest()}else{None},"connected_seconds":duration,
            "mode":if connected{Some(NetworkMode::Tun)}else{None},"holding":false,
            "kill_switch":false,"tun_available":true,"tray_available":false,"mixed_port":port,"message":issue
        }))
    }).await
}
#[tauri::command]
async fn exit_information(state:State<'_,Shared>)->Result<ExitInfo,String>{
    let state=state.inner().clone();
    tauri::async_runtime::spawn_blocking(move||{
        let (revision,network_revision,port,selection,auto,mode)={
            let s=state.lock().map_err(|_|"应用状态损坏")?;
            let a=s.active.as_ref().ok_or("未连接")?;
            if s.vpn()?.state!="running"{return Err("未连接".into());}
            let selection=a.selection("proxy")?;
            let auto=if selection==0 {Some(a.selection("auto")?)}else{None};
            (s.revision,s.vpn()?.network_revision,a.port,selection,auto,a.mode()?)
        };
        let result=exit_info::query(port);
        let mut s=state.lock().map_err(|_|"应用状态损坏")?;
        let a=s.active.as_ref().ok_or("连接已变化，请重新检测")?;
        if s.revision!=revision || a.port!=port || a.selection("proxy")?!=selection ||
            a.mode()?!=mode || (selection==0 && Some(a.selection("auto")?)!=auto) || {let vpn=s.vpn()?;vpn.state!="running" || vpn.network_revision!=network_revision} {return Err("连接已变化，请重新检测".into());}
        let verified=result.as_ref().is_ok_and(|v|v.ipv4.is_some()||v.ipv6.is_some());
        let error=if verified{None}else{Some(result.as_ref().err().cloned().unwrap_or("无法验证实际出口".into()))};
        s.exit=Some((revision,selection,auto,mode,verified,error,Instant::now()));result
    }).await.map_err(|_|"出口检测任务失败")?
}
#[tauri::command]
async fn about(app:AppHandle)->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(move||{
        let v=app.state::<AndroidBridge<tauri::Wry>>().status()?;
        let core_error=if v.version.is_none(){Some("核心不可用")}else{None};
        Ok(json!({"updates_configured":false,"app_version":app.package_info().version.to_string(),
            "core_version":v.version,"core_error":core_error}))
    }).await.map_err(|_|"读取版本失败")?
}

#[tauri::command]
async fn cancel_node_probe(state:State<'_,Shared>)->Result<(),String>{
    let s=state.inner().lock().map_err(|_|"应用状态损坏")?;
    if let Some(cancel)=&s.probe{cancel.store(true,Ordering::Relaxed);}
    Ok(())
}
#[tauri::command]
async fn test_node_delays(state:State<'_,Shared>,app:AppHandle,ids:Vec<usize>)->Result<bool,String>{
    let shared=state.inner().clone();
    tauri::async_runtime::spawn_blocking(move||{
        let (controller,secret,cancel,temporary)={
            let mut s=shared.lock().map_err(|_|"应用状态损坏")?;
            if ids.is_empty() || ids.len()>s.nodes.len() || ids.iter().copied().collect::<std::collections::HashSet<_>>().len()!=ids.len() ||
                ids.iter().any(|id|!s.nodes.iter().any(|n|n.id==*id)){
                return Err("测速节点无效".into());
            }
            if s.probe.is_some(){return Err("测速正在进行".into());}
            let observed=s.vpn()?;
            let (controller,secret,temporary)=if observed.state=="running" {
                let a=s.active.as_ref().ok_or("现有 VPN 状态未获确认")?;
                (a.controller,a.secret.clone(),false)
            } else if observed.state=="stopped" && s.active.is_none() {
                let [mixed,controller,_]=litchi_native::core::free_ports().map_err(|_|"无法分配测速端口")?;
                let secret=format!("{:032x}{:032x}",rand::random::<u128>(),rand::random::<u128>());
                let nodes:Vec<_>=s.nodes.iter().filter(|n|ids.contains(&n.id)).cloned().collect();
                let config=litchi_android_bridge::profile::build_probe(&s.dir,&nodes,mixed,controller,&secret)?;
                let encoded=serde_json::to_string(&config).map_err(|_|"测速配置编码失败")?;
                if s.bridge().start_probe(&encoded)?.state!="probing" { return Err("测速核心启动未获确认".into()); }
                (controller,secret,true)
            } else { return Err("当前连接状态不可测速".into()); };
            let cancel=Arc::new(AtomicBool::new(false));s.probe=Some(cancel.clone());(controller,secret,cancel,temporary)
        };
        struct Clear(Shared,bool);
        impl Drop for Clear{fn drop(&mut self){if let Ok(mut s)=self.0.lock(){
            if self.1 && s.vpn().is_ok_and(|v|v.state=="probing") {
                if let Err(e)=s.bridge().stop_probe(){s.issue=Some(e);}
            }
            s.probe=None;
        }}}
        let mut clear=Clear(shared.clone(),temporary);
        let client=reqwest::blocking::Client::builder().no_proxy().timeout(Duration::from_secs(8)).build().map_err(|_|"无法连接核心")?;
        for batch in ids.chunks(5) {
            if cancel.load(Ordering::Relaxed){break;}
            let results=std::thread::scope(|scope|{
                let jobs:Vec<_>=batch.iter().map(|&id|{
                    let c=&client;let secret=&secret;
                    scope.spawn(move||{
                        let response=(||{
                            #[derive(Deserialize)]struct Delay{delay:u64}
                            let value:Delay=c.get(format!("http://127.0.0.1:{controller}/proxies/node-{id}/delay"))
                                .bearer_auth(secret).query(&[("url","https://www.gstatic.com/generate_204"),("timeout","5000")])
                                .send().ok()?.error_for_status().ok()?.json().ok()?;
                            (value.delay>0).then_some(value.delay)
                        })();
                        DelayResult{id,delay_ms:response,error:response.is_none().then(||"节点端到端测速失败".into())}
                    })
                }).collect();
                jobs.into_iter().map(|j|j.join().expect("测速线程")).collect::<Vec<_>>()
            });
            if cancel.load(Ordering::Relaxed){break;}
            app.emit("node-delays",results).map_err(|_|"测速结果通知失败")?;
        }
        if temporary {
            let s=shared.lock().map_err(|_|"应用状态损坏")?;
            if s.vpn()?.state=="probing" && s.bridge().stop_probe()?.state!="stopped"{
                return Err("测速核心未确认关闭".into());
            }
            clear.1=false;
        }
        Ok(!cancel.load(Ordering::Relaxed))
    }).await.map_err(|_|"测速失败")?
}

pub fn run(){
    tauri::Builder::default()
        .plugin(litchi_android_bridge::init())
        .setup(|app|{
            let dir=app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let mut preferences=Preferences::load(&dir).map_err(std::io::Error::other)?;
            preferences.network_mode=NetworkMode::Tun;
            preferences.kill_switch=false;preferences.silent_start=false;preferences.auto_update=false;
            app.manage(Arc::new(Mutex::new(Session{app:app.handle().clone(),dir,
                panel:None,guest_panel:None,nodes:vec![],selection:None,preferences,
                active:None,traffic:TrafficMeter::default(),revision:0,network_revision:0,exit:None,invalid:None,
                issue:None,probe:None,panel_ops:0})));
            let shared=app.state::<Shared>().inner().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(60));
                let panel = match shared.lock() {
                    Ok(s) if s.active.is_some() => s.panel.clone(),
                    _ => None,
                };
                let Some(panel)=panel else { continue };
                if let Err(error)=panel.check_session() {
                    if let Some(reason)=classify_panel_auth_error(&error) {
                        if let Ok(mut s)=shared.lock() {
                            if s.panel.as_ref().is_some_and(|current|current.same_session(&panel)) {
                                s.invalidated(reason.message());
                            }
                        }
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            restore_session,auth_config,send_email_code,register_account,reset_password,open_auth_page,
            login,login_two_factor,refresh_nodes,logout,check_session,account,catalog,orders,order_detail,
            payment_methods,check_coupon,create_order,create_topup,cancel_order,checkout_order,reset_subscription,
            telegram_status,copy_telegram_bind,open_telegram,account_reminders,update_reminder,account_sessions,
            revoke_other_session,change_password,traffic_records,gift_check,gift_redeem,invite_info,invite_config,
            invite_link,invite_create,commission_details,transfer_commission,request_withdrawal,tickets,ticket_detail,
            ticket_image_enabled,upload_ticket_image,ticket_image,create_ticket,reply_ticket,close_ticket,notices,
            popup_notice,open_support_link,select_node,set_routing_mode,set_dns_mode,set_theme,set_language,
            connect,disconnect,status,exit_information,about,cancel_node_probe,test_node_delays
        ])
        .run(tauri::generate_context!()).expect("Litchi Android application");
}
