"""Visual-only renderer fixture; NOT a backend, proxy, TUN or installer test.
Runs the actual production renderer build and captures layout/keyboard/appearance
using a disposable Windows Chromium browser with strictly synthetic IPC data.
"""
import os
import re
import json
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from playwright.sync_api import sync_playwright, expect

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "qa" / "visual-output"
OUT.mkdir(exist_ok=True)
ARTBOARD=json.loads((ROOT/"qa"/"ardot_layout_contract.json").read_text(encoding="utf-8"))
SCRIPT = r"""
(() => {
 let prefs={network_mode:"system",proxy_mode:"rule",dns_mode:"system",kill_switch:true,theme:"system",language:"zh_CN",silent_start:false,auto_update:true};
 let start={enabled:false,silent:false};
 const nodes=[{id:1,name:"香港 02 · 高速线路",protocol:"vless",tags:["原生线路","流媒体"]},{id:2,name:"日本 01",protocol:"shadowsocks",tags:[]},{id:3,name:"美国 · 测试长名称用于检查节点列表宽度",protocol:"trojan",tags:null}];
 const features={shop:true,invite:true,wallet:true,orders:true,traffic:true,tickets:true,gift_card:true,online_devices:false,telegram:true};
 const now=Math.floor(Date.now()/1000);
 const currency={currency:"CNY",currency_symbol:"¥"};
 const acc={email:"preview@example.invalid",balance_cents:5800,banned:false,plan_name:"标准套餐",plan_id:1,discount_percent:0,expired_at:now+86400*30,uploaded_bytes:1024**3*3,downloaded_bytes:1024**3*13,quota_bytes:1024**3*100,device_limit:3,speed_limit:100,next_reset_at:now+86400*18,currency};
 const plan={id:1,name:"标准套餐",transfer_enable:100,device_limit:3,speed_limit:100,month_price:1500,quarter_price:3900,half_year_price:null,year_price:12000,two_year_price:null,onetime_price:null,reset_price:300};
 let callbackId=0;const callbacks=new Map(),listeners=new Map();
 window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:()=>{}};
 window.__TAURI_INTERNALS__={transformCallback:callback=>{const id=++callbackId;callbacks.set(id,callback);return id},invoke:async(cmd,args={})=>{
   switch(cmd){
    case "status":return {connected:true,selection:1,auto_node:null,preferences:prefs,routing_mode:"rule",settings_warning:null,traffic:{upload_bps:1024*58,download_bps:1024*1024*4.3,session_bytes:1024*1024*143,connections:17},connected_seconds:3604,mode:"system",holding:false,kill_switch:true,tun_available:true,tray_available:true,mixed_port:7890,message:null,session_invalid:window.__sessionInvalid??null,preparing_tun:false,installing_update:false,protection_confirmed:true,exit_verified:null,exit_probe_error:null};
    case "restore_session":return {nodes,node_error:null,session_error:null,requires_two_factor:false,features};
    case "plugin:event|listen":listeners.set(args.event,args.handler);return args.handler;
    case "plugin:event|unlisten":listeners.delete(args.event);callbacks.delete(args.eventId);return;
    case "test_node_delays":{
      window.__lastProbe=[...args.ids];
      const cb=callbacks.get(listeners.get("node-delays"));
      if(!cb)throw Error("missing probe listener");
      cb({event:"node-delays",id:listeners.get("node-delays"),payload:args.ids.map(id=>({id,delay_ms:88,error:null}))});
      return true;
    }
    case "select_node":window.__lastSelected=args.id;return;
    case "check_session":window.__authChecks=(window.__authChecks||0)+1;if(window.__authTransportFail)throw Error("QA transport offline");if(window.__authRevoke){window.__sessionInvalid="登录会话已失效，请重新登录";throw Error(window.__sessionInvalid)}return;
    case "refresh_nodes":window.__refreshCalls=(window.__refreshCalls||0)+1;if(window.__refreshFail)throw Error("QA subscription offline");return {nodes:window.__freshNodes??nodes,node_error:null};
    case "account":return acc;
    case "exit_information":window.__exitCalls=(window.__exitCalls||0)+1;return {ipv4:"203.0.113.24",ipv6:"2001:db8::24",country:"HK",region:"Hong Kong",city:"Hong Kong",ipv4_error:null,ipv6_error:null,location_error:null};
    case "auth_config":return {is_captcha:0,is_email_verify:1,is_invite_force:0,email_whitelist_suffix:0,captcha_type:"",app_url:null,tos_url:null};
    case "popup_notice":return null;
    case "get_startup":return start;
    case "set_startup":start=args;prefs.silent_start=args.silent;return start;
    case "check_updates":return {status:"unconfigured"};
    case "set_auto_update":prefs={...prefs,auto_update:args.enabled};return;
    case "install_update":throw Error("安装程序未启动或授权已取消");
    case "about":return {updates_configured:false,app_version:"0.1.0",core_version:"1.13.13",core_error:null};
    case "set_theme":prefs={...prefs,theme:args.theme};return;
    case "set_language":prefs={...prefs,language:args.language};return;
    case "set_tray_locale":return;
    case "repair_owned_proxy":return "系统代理配置正常";
    case "catalog":return {currency,plans:[plan]};
    case "orders":return [{trade_no:"QA-ORDER-001",plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3,total_amount:1500,handling_amount:0,balance_amount:0,discount_amount:0,surplus_amount:0,surplus_credit:0,created_at:now,paid_at:now}];
    case "order_detail":return {trade_no:args.tradeNo,plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3,total_amount:1500,handling_amount:0,balance_amount:0,discount_amount:0,surplus_amount:0,surplus_credit:0,created_at:now,paid_at:now};
    case "payment_methods":return [];
    case "tickets":return [];
    case "ticket_image_enabled":return true;
    case "notices":return {data:[],total:0};
    case "knowledge":case "knowledge_detail":throw Error("Knowledge base must not be called from desktop UI");
    case "invite_info":return {codes:[],stat:[0,0,0,0,0]};
    case "invite_link":return "https://example.invalid/register?code="+encodeURIComponent(args.code);
    case "invite_config":return {currency:"CNY",currency_symbol:"¥",withdraw_close:1,withdraw_methods:[]};
    case "commission_details":return {data:[],total:0};
    case "telegram_status":return {bound:false,bot_username:"Litchi_QA_bot",bot_error:null};
    case "account_reminders":return {remind_expire:true,remind_traffic:false};
    case "account_sessions":return [{id:"1",is_current:true,device:"Windows",ip:"192.0.2.1",last_used_at:now,created_at:now,expires_at:now+86400}];
    case "traffic_records":return [{u:128000,d:550000,record_at:now,server_rate:1}];
    default:throw Error("Visual-only fixture: "+cmd);
   }
 }};
})();
"""
class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, format, *args):
        pass

def geometry(page, label):
    width=page.evaluate("""() => {const main=document.querySelector('.page-content');return [document.documentElement.scrollWidth,innerWidth,main.scrollWidth,main.clientWidth]}""")
    assert width[0] <= width[1]+1 and width[2] <= width[3]+1, (label,width)

def browser_path():
    paths = [
        os.environ.get("LITCHI_VISUAL_BROWSER",""),
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ]
    return next((x for x in paths if x and Path(x).is_file()),None)

def main():
    # Styles must reference shared semantic theme tokens, not per-component values.
    css=(ROOT/"src"/"style.css").read_text(encoding="utf-8")
    assert not re.search(r"#[0-9a-fA-F]{3,8}\b|rgba?\(",css)
    assert all(v.startswith("var(") for v in re.findall(r"border-radius:([^;}]+)",css))
    spacing=re.findall(r"(?<![\w-])(?:padding(?:-[\w-]+)?|margin(?:-[\w-]+)?|gap|row-gap|column-gap):([^;}]+)",css)
    assert not any(re.search(r"(?<![\w-])-?\d+px\b",v) for v in spacing)
    executable=browser_path()
    assert executable, "Windows Chromium executable required for visual acceptance"
    server=ThreadingHTTPServer(("127.0.0.1",0),partial(QuietHandler,directory=ROOT/"dist"))
    thread=Thread(target=server.serve_forever,daemon=True)
    thread.start()
    url=f"http://127.0.0.1:{server.server_port}"
    try:
        with sync_playwright() as p:
            browser=p.chromium.launch(executable_path=executable,headless=True)
            for w,h in [(960,680),(900,700),(1120,840),(880,640),(720,560)]:
                page=browser.new_page(viewport={"width":w,"height":h},color_scheme="light",locale="zh-CN")
                errors=[]
                page.on("pageerror",lambda e:errors.append(str(e)))
                page.add_init_script(SCRIPT)
                # No external page or real API traffic; every visual fixture
                # response is synthetic and the built assets stay loopback.
                page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
                page.goto(url,wait_until="networkidle")
                page.get_by_text("203.0.113.24",exact=True).wait_for(timeout=5000)
                expect(page.get_by_role("button",name="展开连接信息",exact=True)).to_be_visible()
                page.screenshot(path=str(OUT/f"connect-collapsed-light-{w}.png"))
                page.get_by_role("button",name="展开连接信息",exact=True).click()
                page.get_by_text("香港 02 · 高速线路",exact=True).first.wait_for(timeout=5000)
                page.get_by_text("203.0.113.24",exact=True).wait_for()
                expect(page.get_by_text("2001:db8::24",exact=True)).to_be_visible()
                expect(page.get_by_text("中国香港",exact=True)).to_be_visible()
                geometry(page,f"connect {w}")
                primary=page.get_by_role("button",name="断开连接",exact=True)
                assert primary.bounding_box()["y"]+primary.bounding_box()["height"] <= h, "primary action below fold"
                if (w,h)==(960,680):
                    for selector,expected in [(".window-titlebar",(0,0,960,44)),(".app-sidebar",(0,44,72,636)),(".connect-button",(369,211,294,62)),(".dock-card",(96,484,840,148))]:
                        box=page.locator(selector).bounding_box()
                        for key,x in zip(("x","y","width","height"),expected):
                            assert abs(box[key]-x)<=15,(selector,key,box[key],x)
                page.screenshot(path=str(OUT/f"connect-light-{w}.png"))
                page.get_by_role("button",name="收起连接信息",exact=True).click()
                expect(page.get_by_role("button",name="节点选择",exact=True)).not_to_be_visible()
                page.get_by_role("button",name="展开连接信息",exact=True).click()
                expect(page.get_by_role("button",name="节点选择",exact=True)).to_be_visible()
                page.get_by_role("button",name="节点选择",exact=True).click()
                expect(page.get_by_role("heading",name="节点",exact=True)).to_be_visible()
                expect(page.get_by_role("combobox",name="筛选协议")).to_have_count(0)
                expect(page.get_by_role("combobox",name="延迟")).to_have_count(0)
                expect(page.locator(".node-list .node-tag")).to_have_count(2)
                expect(page.locator(".node-list .node-tag").first).to_have_text("原生线路")
                expect(page.locator(".node-list .node-tag").last).to_have_text("流媒体")
                expect(page.get_by_text("Vless",exact=True)).to_have_count(0)
                page.get_by_role("textbox",name="搜索节点").fill("流媒体")
                expect(page.locator(".node-row")).to_have_count(1)
                page.get_by_role("textbox",name="搜索节点").fill("")
                assert page.locator(".nodes-view .page-header").evaluate("(e)=>getComputedStyle(e).minHeight")=="32px"
                assert page.locator(".nodes-view .tool-button").first.evaluate("(e)=>getComputedStyle(e).height")=="32px"
                expect(page.get_by_role("button",name="批量测速",exact=True)).to_have_count(0)
                expect(page.locator(".node-list input[type=checkbox]")).to_have_count(0)
                rows=page.locator(".node-list .node-row")
                assert rows.count()==3
                if w>=900:
                    first,second,third=(rows.nth(i).bounding_box() for i in range(3))
                    assert abs(first["y"]-second["y"])<1 and abs(first["width"]-second["width"])<1 and third["y"]>first["y"], (w,first,second,third)
                geometry(page,f"nodes {w}")
                page.screenshot(path=str(OUT/f"nodes-light-{w}.png"))
                probe=page.get_by_role("button",name="测试该节点端到端延迟 日本 01",exact=True)
                expect(probe.locator("svg")).to_be_visible()
                probe.click()
                expect(probe).to_contain_text("88 ms")
                assert page.evaluate("window.__lastProbe")==[2]
                assert page.evaluate("window.__lastSelected ?? null") is None
                page.get_by_role("button",name="全部测速",exact=True).click()
                assert page.evaluate("window.__lastProbe")==[1,2,3]
                expect(rows.first.locator(".node-delay")).to_contain_text("88 ms")
                page.get_by_role("button",name="套餐",exact=True).click()
                page.get_by_role("button",name="礼品卡兑换",exact=True).click()
                expect(page.get_by_role("dialog",name="礼品卡兑换")).to_be_visible()
                page.get_by_role("dialog",name="礼品卡兑换").get_by_role("button",name="关闭",exact=True).click()
                page.get_by_role("button",name="套餐",exact=True).click()
                page.get_by_role("button",name="选择套餐",exact=True).click()
                expect(page.get_by_role("dialog",name="购买套餐")).to_be_visible()
                page.get_by_role("dialog",name="购买套餐").get_by_role("button",name="关闭",exact=True).click()
                expect(page.get_by_role("dialog",name="购买套餐")).not_to_be_visible()
                page.get_by_role("button",name="连接",exact=True).click()
                page.get_by_role("button",name="设置",exact=True).click()
                page.get_by_text("核心版本",exact=True).wait_for()
                geometry(page,f"settings {w}")
                page.screenshot(path=str(OUT/f"settings-light-{w}.png"))
                trigger=page.locator(".quick-prefs").get_by_role("button",name="主题",exact=True)
                trigger.click()
                theme=page.get_by_role("menuitemradio",name="深色",exact=True)
                theme.focus()
                assert theme.evaluate("(el) => document.activeElement === el"), "keyboard focus missing"
                theme.click()
                page.wait_for_function("document.documentElement.dataset.theme === 'dark'")
                geometry(page,f"settings-dark {w}")
                page.screenshot(path=str(OUT/f"settings-dark-{w}.png"))
                nav=page.get_by_role("navigation",name="主导航")
                for title in ["连接","节点","套餐","账户"]:
                    nav.get_by_role("button",name=title,exact=True).click()
                    page.wait_for_timeout(250)
                    if title=="连接":
                        if page.get_by_role("button",name="收起连接信息",exact=True).is_visible():
                            page.get_by_role("button",name="收起连接信息",exact=True).click()
                        page.screenshot(path=str(OUT/f"connect-collapsed-dark-{w}.png"))
                        page.get_by_role("button",name="展开连接信息",exact=True).click()
                    geometry(page,f"{title} {w}")
                    page.screenshot(path=str(OUT/f"dark-{w}-{title}.png"))
                for sub in ["账户偏好","订单记录","邀请好友","修改密码","Telegram 通知","流量明细","充值","提现","划转","工单支持"]:
                    nav.get_by_role("button",name="账户",exact=True).click()
                    page.get_by_role("button",name=sub,exact=True).click()
                    page.wait_for_timeout(200)
                    geometry(page,f"account {sub} {w}")
                    page.screenshot(path=str(OUT/f"dark-{w}-{sub}.png"))
                    if sub in ["账户偏好","修改密码","充值","提现","划转","礼品卡兑换"]:
                        page.get_by_role("dialog").get_by_role("button",name="关闭",exact=True).click()
                    if sub=="订单记录":
                        page.get_by_role("button",name="标准套餐",exact=False).click()
                        expect(page.get_by_role("dialog",name="订单详情")).to_be_visible()
                        page.get_by_role("dialog",name="订单详情").get_by_role("button",name="关闭",exact=True).click()
                page.get_by_role("button",name="新建工单",exact=True).click()
                expect(page.get_by_role("dialog",name="新建工单")).to_be_visible()
                page.get_by_role("dialog",name="新建工单").get_by_role("button",name="关闭",exact=True).click()
                expect(page.get_by_role("button",name="公告",exact=True)).to_have_count(0)
                geometry(page,f"tickets {w}")
                expect(page.get_by_role("button",name="使用帮助",exact=True)).to_have_count(0)
                page.get_by_role("button",name="设置",exact=True).click()
                page.locator(".quick-prefs").get_by_role("button",name="主题",exact=True).click()
                page.get_by_role("menuitemradio",name="浅色",exact=True).click()
                page.wait_for_function("document.documentElement.dataset.theme === 'light'")
                for sub in ["订单记录","邀请好友","Telegram 通知","流量明细","工单支持"]:
                    page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
                    page.get_by_role("button",name=sub,exact=True).click()
                    page.wait_for_timeout(180)
                    geometry(page,f"light detail {sub} {w}")
                    if sub=="流量明细":
                        expect(page.locator(".traffic-overview .traffic-quota")).to_be_visible()
                        expect(page.get_by_role("heading",name="流量趋势",exact=True)).to_be_visible()
                        expect(page.locator(".traffic-day")).to_have_count(1)
                        page.get_by_role("button",name="30天",exact=True).click()
                        expect(page.locator(".traffic-day")).to_have_count(1)
                    if sub=="邀请好友":
                        expect(page.locator(".metric-grid.four .metric-tile")).to_have_count(4)
                    if sub=="订单记录":
                        query=page.get_by_role("textbox",name="搜索订单")
                        query.fill("not-present")
                        expect(page.locator(".history-row")).to_have_count(0)
                        query.fill("")
                        expect(page.locator(".history-row")).to_have_count(1)
                    page.screenshot(path=str(OUT/f"light-detail-{w}-{sub}.png"))
                page.get_by_role("navigation",name="主导航").get_by_role("button",name="设置",exact=True).click()
                page.locator(".quick-prefs").get_by_role("button",name="语言",exact=True).click()
                page.get_by_role("menuitemradio",name="EN English",exact=True).click()
                page.wait_for_function("document.documentElement.lang === 'en-US'")
                page.get_by_role("heading",name="Settings",exact=True).wait_for()
                geometry(page,f"English settings {w}")
                page.screenshot(path=str(OUT/f"english-settings-{w}.png"))
                nav=page.get_by_role("navigation",name="Main navigation")
                for title in ["Connect","Nodes","Plans","Account"]:
                    nav.get_by_role("button",name=title,exact=True).click()
                    page.wait_for_timeout(200)
                    geometry(page,f"English {title} {w}")
                page.get_by_role("button",name="Settings",exact=True).click()
                page.locator(".quick-prefs").get_by_role("button",name="Language",exact=True).click()
                page.get_by_role("menuitemradio",name="TW 繁體中文",exact=True).click()
                page.wait_for_function("document.documentElement.lang === 'zh-TW'")
                page.get_by_role("heading",name="設定",exact=True).wait_for()
                geometry(page,f"Traditional settings {w}")
                page.screenshot(path=str(OUT/f"traditional-settings-{w}.png"))
                assert not errors, errors
                page.close()
            # Populated, synthetic records also exercise the artboard's hierarchy.
            populated=SCRIPT.replace('case "traffic_records":return [{u:128000,d:550000,record_at:now,server_rate:1}];','case "traffic_records":return Array.from({length:7},(_,i)=>({u:(i+1)*1024**2,d:(8-i)*1024**2*(i%3+1),record_at:now-i*86400,server_rate:1}));')
            populated=populated.replace('case "invite_info":return {codes:[],stat:[0,0,0,0,0]};','case "invite_info":return {codes:[{code:"DEMO2026",pv:12,created_at:now}],stat:[12,2600,800,20,1800]};').replace('case "commission_details":return {data:[],total:0};','case "commission_details":return {data:[{id:1,order_amount:4000,get_amount:800,trade_no:"QA-ORDER-001",created_at:now},{id:2,order_amount:9000,get_amount:1800,trade_no:"QA-ORDER-002",created_at:now-86400}],total:2};')
            populated=populated.replace('case "tickets":return [];','case "tickets":return [{id:1,subject:"无法连接节点",level:1,status:0,reply_status:0,message:null,updated_at:now},{id:2,subject:"套餐续费咨询",level:0,status:1,reply_status:1,message:null,updated_at:now-86400},{id:3,subject:"支付问题",level:2,status:1,reply_status:1,message:null,updated_at:now-172800}];').replace('case "ticket_image_enabled":return true;','case "ticket_detail":return {id:args.id,subject:"无法连接节点",level:1,status:0,reply_status:0,message:[],updated_at:now};case "ticket_image_enabled":return true;')
            populated=populated.replace('case "orders":return [{trade_no:"QA-ORDER-001",plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3,total_amount:1500,handling_amount:0,balance_amount:0,discount_amount:0,surplus_amount:0,surplus_credit:0,created_at:now,paid_at:now}];','case "orders":return [0,3,2].map((status,i)=>({trade_no:"QA-ORDER-00"+(i+1),plan_id:1,plan:{name:"标准套餐"},period:"month_price",status,total_amount:1500,handling_amount:0,balance_amount:0,discount_amount:0,surplus_amount:0,surplus_credit:0,created_at:now-i*86400,paid_at:status===3?now:null}));')
            # Detail response agrees with the synthetic list status.
            populated=populated.replace('trade_no:args.tradeNo,plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3','trade_no:args.tradeNo,plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:({"QA-ORDER-001":0,"QA-ORDER-002":3,"QA-ORDER-003":2})[args.tradeNo]')
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.add_init_script(populated)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            for sub,filename in [("流量明细","traffic"),("邀请好友","invite"),("订单记录","orders"),("工单支持","tickets"),("Telegram 通知","telegram")]:
                page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
                page.get_by_role("button",name=sub,exact=True).click()
                page.wait_for_timeout(200)
                if filename=="traffic":
                    expect(page.locator(".traffic-day")).to_have_count(7)
                elif filename=="invite":
                    expect(page.locator(".metric-grid.four .metric-tile")).to_have_count(4)
                    expect(page.get_by_text("DEMO2026",exact=True)).to_be_visible()
                    expect(page.get_by_label("邀请链接",exact=True)).to_have_value("https://example.invalid/register?code=DEMO2026")
                elif filename=="orders":
                    expect(page.locator(".history-row")).to_have_count(3)
                    page.get_by_role("button",name="已取消",exact=True).click()
                    expect(page.locator(".history-row")).to_have_count(1)
                    page.get_by_role("button",name="全部",exact=True).click()
                elif filename=="tickets":
                    page.get_by_role("button",name="工单",exact=True).click()
                    expect(page.locator(".ticket-history-row")).to_have_count(3)
                geometry(page,filename)
                page.screenshot(path=str(OUT/f"artboard-{filename}.png"))
            page.close()
            # MCP design contract: purchase, payment and order detail are separate
            # rendered dialogs. Synthetic IPC checks UI routing and exact amounts;
            # real Rust-Xboard and Windows jobs separately validate the backend.
            flow=SCRIPT.replace('const now=Math.floor(Date.now()/1000);','const now=Math.floor(Date.now()/1000);let created=null;window.__flowCalls=[];')
            flow=flow.replace('case "orders":return [{trade_no:"QA-ORDER-001",plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3,total_amount:1500,handling_amount:0,balance_amount:0,discount_amount:0,surplus_amount:0,surplus_credit:0,created_at:now,paid_at:now}];','case "orders":return created?[created]:[];')
            flow=flow.replace('case "order_detail":return {trade_no:args.tradeNo,plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3,total_amount:1500,handling_amount:0,balance_amount:0,discount_amount:0,surplus_amount:0,surplus_credit:0,created_at:now,paid_at:now};','case "order_detail":if(!created||created.trade_no!==args.tradeNo)throw Error("unknown order");return created;')
            flow=flow.replace('case "payment_methods":return [];','''case "payment_methods":return [{id:7,name:"QA Pay",handling_fee_fixed:25,handling_fee_percent:0},{id:8,name:"QA Other",handling_fee_fixed:0,handling_fee_percent:0}];
    case "check_coupon":window.__flowCalls.push({cmd,args});return {name:"QA discount",type:1,value:100};
    case "create_order":window.__flowCalls.push({cmd,args});created={trade_no:"QA-FLOW",plan_id:args.planId,plan:{name:"标准套餐"},period:args.period,status:0,total_amount:args.expectedPrice-(args.couponCode?100:0),handling_amount:0,balance_amount:0,discount_amount:args.couponCode?100:0,surplus_amount:0,surplus_credit:0,created_at:now,paid_at:null};return created.trade_no;
    case "checkout_order":window.__flowCalls.push({cmd,args});if(args.tradeNo!==created.trade_no||args.method!==7||args.expectedPayable!==created.total_amount+25)throw Error("wrong payment quote");return {kind:"qr",value:"QA-ONLY-NOT-REAL-PAYMENT"};
    case "cancel_order":window.__flowCalls.push({cmd,args});created={...created,status:2};return true;''')
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.add_init_script(flow)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="套餐",exact=True).click()
            page.get_by_role("button",name="选择套餐",exact=True).click()
            purchase=page.get_by_role("dialog",name="购买套餐")
            expect(purchase).to_be_visible()
            assert abs(purchase.bounding_box()["width"]-ARTBOARD["purchase"]["width"])<=1
            cols=page.locator(".purchase-layout").evaluate("(el)=>getComputedStyle(el).gridTemplateColumns")
            assert len(cols.split())==2, cols
            expect(purchase.get_by_role("heading",name="订单摘要")).to_be_visible()
            purchase.get_by_role("button",name="季付",exact=False).click()
            purchase.get_by_label("优惠券（选填）").fill("QA123456")
            purchase.get_by_role("button",name="验证",exact=True).click()
            expect(purchase.get_by_text("已应用",exact=True)).to_be_visible()
            expect(purchase.locator(".purchase-total")).to_contain_text("¥38.00")
            page.screenshot(path=str(OUT/"mcp-purchase.png"))
            purchase.get_by_role("button",name="确认创建订单",exact=True).click()
            payment=page.get_by_role("dialog",name="完成支付")
            expect(payment).to_be_visible()
            assert abs(payment.bounding_box()["width"]-ARTBOARD["payment"]["width"])<=1
            expect(payment.get_by_role("button",name="继续支付",exact=True)).to_be_disabled()
            payment.get_by_role("button",name="QA Pay",exact=True).click()
            expect(payment.locator(".payment-summary")).to_contain_text("¥38.25")
            page.screenshot(path=str(OUT/"mcp-payment.png"))
            payment.get_by_role("button",name="继续支付",exact=True).click()
            expect(payment.get_by_alt_text("付款二维码")).to_be_visible()
            assert page.evaluate("window.__flowCalls.some(x=>x.cmd==='checkout_order'&&x.args.expectedPayable===3825&&x.args.method===7)")
            payment.get_by_role("button",name="关闭",exact=True).click()
            page.locator(".order-card").get_by_role("button",name="取消订单",exact=True).click()
            detail=page.get_by_role("dialog",name="订单详情")
            expect(detail).to_be_visible()
            assert abs(detail.bounding_box()["width"]-ARTBOARD["order"]["width"])<=1
            expect(detail.get_by_role("button",name="确认取消订单",exact=True)).to_be_visible()
            assert not page.evaluate("window.__flowCalls.some(x=>x.cmd==='cancel_order')")
            detail.get_by_role("button",name="确认取消订单",exact=True).click()
            expect(detail.get_by_text("已取消",exact=True)).to_be_visible()
            assert page.evaluate("window.__flowCalls.filter(x=>x.cmd==='cancel_order').length===1")
            page.close()
            # The actual approved F artboard includes an unpaid-order bar.
            # This is a synthetic screenshot fixture, not a live payment.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.add_init_script(SCRIPT.replace('period:"month_price",status:3,total_amount:1500','period:"month_price",status:0,total_amount:1500'))
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            expect(page.get_by_text("有 1 笔未支付订单",exact=True)).to_be_visible()
            expect(page.get_by_text("203.0.113.24",exact=True)).to_be_visible()
            page.get_by_role("button",name="展开连接信息",exact=True).click()
            geometry(page,"approved F expanded")
            for selector,expected in [(".window-titlebar",(0,0,960,44)),(".home-banner",(156,52,720,38)),(".connect-button",(369,211,294,62)),(".dock-card",(96,484,840,148)),(".connection-info",(201,332,630,46))]:
                box=page.locator(selector).bounding_box()
                for key,x in zip(("x","y","width","height"),expected):
                    assert abs(box[key]-x)<=15,(selector,key,box[key],x)
            node_box=page.locator(".dock-node").bounding_box()
            mode_box=page.locator(".connection-mode-grid").bounding_box()
            stats_box=page.locator(".dock-stats").bounding_box()
            assert node_box["x"]+node_box["width"]<=mode_box["x"] and mode_box["x"]+mode_box["width"]<=stats_box["x"]
            assert abs((node_box["y"]+node_box["height"]/2)-(mode_box["y"]+mode_box["height"]/2))<3
            assert abs((stats_box["y"]+stats_box["height"]/2)-(mode_box["y"]+mode_box["height"]/2))<3
            expect(page.locator(".dock-stats")).to_contain_text("84 GB")
            expect(page.locator(".dock-stats")).to_contain_text("143 MB")
            expect(page.locator(".dock-stats")).to_contain_text("58 KB/s")
            expect(page.locator(".dock-stats")).to_contain_text("4.3 MB/s")
            assert page.locator(".dock-card").evaluate("(e)=>getComputedStyle(e).backgroundColor")=="rgb(255, 255, 255)"
            assert page.locator(".connect-button").evaluate("(e)=>getComputedStyle(e).backgroundColor")=="rgb(19, 126, 75)"
            assert page.locator(".app-sidebar button[aria-current=page]").evaluate("(e)=>getComputedStyle(e).backgroundColor")=="rgb(238, 236, 255)"
            rail=page.locator(".app-sidebar").bounding_box()
            settings=page.locator(".app-sidebar .desktop-nav > button:last-child").bounding_box()
            first=page.locator(".app-sidebar .desktop-nav > button").first.bounding_box()
            assert abs((first["y"]+settings["y"]+settings["height"])/2-(rail["y"]+rail["height"]/2))<=3
            assert page.locator(".dock-handle").bounding_box()["y"]+page.locator(".dock-handle").bounding_box()["height"]<=660
            assert page.locator(".connection-mode-grid").evaluate("(e)=>getComputedStyle(e).gap")=="12px"
            assert page.locator(".app-sidebar button svg").first.get_attribute("stroke-width")=="1.5"
            page.screenshot(path=str(OUT/"approved-f-expanded-light.png"))
            page.get_by_role("button",name="收起连接信息",exact=True).click()
            page.screenshot(path=str(OUT/"approved-f-collapsed-light.png"))
            page.close()
            # A disconnected fixture must not run an external IP lookup.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="dark",locale="zh-CN")
            page.add_init_script(SCRIPT.replace("connected:true,selection:1","connected:false,selection:1"))
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            expect(page.get_by_text("未连接",exact=True)).to_be_visible()
            assert page.evaluate("window.__exitCalls||0")==0
            expect(page.locator(".connection-info")).to_have_count(0)
            expect(page.locator(".connection-info-placeholder")).to_contain_text("连接后显示出口 IP")
            expect(page.locator(".dock-stats")).to_contain_text("连接后显示实时流量")
            expect(page.locator(".dock-stats")).to_contain_text("84 GB")
            page.screenshot(path=str(OUT/"approved-f-disconnected-dark.png"))
            page.close()
            # Extreme values are real data representations, not inferred unlimited quotas.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            extreme=SCRIPT.replace("balance_cents:5800","balance_cents:4487500").replace("quota_bytes:1024**3*100","quota_bytes:1024**3*999999").replace('name:"标准套餐",transfer_enable:100','name:"💎 标准套餐",transfer_enable:999999')
            page.add_init_script(extreme)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            page.locator(".app-sidebar").get_by_role("button",name="账户",exact=True).click()
            expect(page.locator(".wallet-amount")).to_contain_text("44,875.00")
            expect(page.locator(".usage-label")).to_contain_text("976.56 TB")
            geometry(page,"large actual account values")
            page.locator(".app-sidebar").get_by_role("button",name="套餐",exact=True).click()
            expect(page.locator(".plan-heading h2")).to_have_text("标准套餐")
            expect(page.locator(".plan-details")).to_contain_text("976.56 TB")
            geometry(page,"large actual plan values")
            page.close()
            # Signed-out layout: all three entry modes remain reachable.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.add_init_script(SCRIPT.replace('case "restore_session":return {nodes,node_error:null,session_error:null,requires_two_factor:false,features};','case "restore_session":return null;'))
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            expect(page.get_by_role("heading",name="登录",exact=True)).to_be_visible()
            geometry(page,"login")
            page.screenshot(path=str(OUT/"login-light.png"))
            page.get_by_role("button",name="没有账户？ 注册",exact=True).click()
            expect(page.get_by_role("heading",name="注册",exact=True)).to_be_visible()
            geometry(page,"register")
            page.screenshot(path=str(OUT/"register-light.png"))
            page.get_by_role("button",name="找回密码",exact=True).click()
            expect(page.get_by_role("heading",name="找回密码",exact=True)).to_be_visible()
            geometry(page,"reset")
            page.screenshot(path=str(OUT/"reset-light.png"))
            page.close()
            # Configured-preview visual path: automatic checks off, manual
            # check shows exactly the candidate; a simulated UAC cancellation
            # stays explicit. No actual package or backend contact.
            page=browser.new_page(viewport={"width":900,"height":700},color_scheme="light",locale="zh-CN")
            page.add_init_script(SCRIPT.replace("auto_update:true","auto_update:false").replace('status:"unconfigured"','status:"available",update:{version:"0.2.0",changelog:"QA update only"}').replace("updates_configured:false","updates_configured:true"))
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            page.get_by_role("button",name="设置",exact=True).click()
            page.get_by_role("button",name="检查更新",exact=True).click()
            page.get_by_text("新版本可用 · 0.2.0",exact=True).wait_for()
            geometry(page,"update banner")
            expect(page.get_by_text("新版本可用 · 0.2.0",exact=True)).to_be_in_viewport()
            expect(page.get_by_role("button",name="下载并安装",exact=True)).to_be_in_viewport()
            page.screenshot(path=str(OUT/"available-update.png"))
            page.get_by_role("button",name="下载并安装",exact=True).click()
            page.get_by_text("Error: 安装程序未启动或授权已取消",exact=True).wait_for()
            assert page.get_by_role("button",name="下载并安装",exact=True).is_enabled()
            page.close()
            # Notice lane: prioritize updates, rotate notices, pause while hovered
            # or reading, and keep update install flow behind actual user action.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.clock.install()
            announcement=SCRIPT.replace('case "notices":return {data:[],total:0};','case "notices":return {data:[{id:1,title:"QA notice A",content:"First notice",img_url:null,created_at:now,tags:[]},{id:2,title:"QA notice B",content:"Second notice",img_url:null,created_at:now,tags:[]}],total:2};').replace('case "check_updates":return {status:"unconfigured"};','case "check_updates":return {status:"available",update:{version:"0.2.0",changelog:"QA update only"}};')
            page.add_init_script(announcement)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            lane=page.locator(".notice-lane")
            expect(lane).to_contain_text("新版本可用")
            expect(page.locator(".home-content > .update-banner")).to_have_count(0)
            page.clock.run_for(8100)
            expect(lane).to_contain_text("QA notice A")
            lane.hover()
            page.clock.run_for(9000)
            expect(lane).to_contain_text("QA notice A")
            lane.get_by_role("button",name="查看详情",exact=False).click()
            dialog=page.get_by_role("dialog",name="公告")
            expect(dialog.get_by_text("First notice")).to_be_visible()
            page.clock.run_for(9000)
            expect(dialog.get_by_text("First notice")).to_be_visible()
            dialog.get_by_role("button",name="关闭",exact=True).click()
            lane.get_by_role("button",name="下一页").click()
            expect(lane).to_contain_text("QA notice B")
            lane.get_by_role("button",name="下一页").click()
            expect(lane).to_contain_text("新版本可用")
            lane.get_by_role("button",name="查看详情",exact=False).click()
            update=page.get_by_role("dialog",name="软件更新")
            expect(update.get_by_role("button",name="下载并安装")).to_be_visible()
            update.get_by_role("button",name="关闭",exact=True).click()
            page.close()

            # Shared signed-in account refresh and a verified successful node
            # action. Advance the synthetic browser clock, no network/payment.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.clock.install()
            refresh_fixture=SCRIPT.replace('case "account":return acc;', 'case "account":window.__accountCalls=(window.__accountCalls||0)+1;if(window.__accountFail)throw Error("QA account offline");return {...acc,balance_cents:window.__newBalance??acc.balance_cents};').replace('connected:true,selection:1','connected:true,selection:window.__lastSelected??1')
            page.add_init_script(refresh_fixture)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            page.locator(".app-sidebar").get_by_role("button",name="节点",exact=True).click()
            assert page.evaluate("window.__accountCalls")==1
            target=page.locator(".node-row").nth(1).locator(".node-option")
            target.click()
            toast=page.locator(".global-toast")
            expect(toast).to_contain_text("已选择节点")
            assert page.evaluate("window.__lastSelected")==2
            expect(page.locator(".global-toast")).to_have_count(1)
            page.clock.run_for(2600)
            expect(page.locator(".global-toast")).not_to_be_visible()
            # Background failure leaves the prior snapshot readable in Account.
            page.evaluate("window.__accountFail=true")
            page.clock.fast_forward(300100)
            page.locator(".app-sidebar").get_by_role("button",name="账户",exact=True).click()
            expect(page.get_by_text("显示上次成功数据",exact=False)).to_be_visible()
            expect(page.locator(".wallet-amount")).to_contain_text("58.00")
            assert page.evaluate("window.__accountCalls")==2
            page.evaluate("window.__accountFail=false;window.__newBalance=6200")
            page.locator(".account-view").get_by_role("button",name="重试",exact=True).click()
            expect(page.locator(".wallet-amount")).to_contain_text("62.00")
            expect(page.get_by_text("显示上次成功数据",exact=False)).to_have_count(0)
            page.close()
            # A status request slower than the old polling interval must
            # still resolve; consecutive timer ticks may not pile up.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.clock.install()
            slow=SCRIPT.replace('case "status":return {connected:true,selection:1,','case "status":{window.__statusInFlight=(window.__statusInFlight||0)+1;window.__maxStatusInFlight=Math.max(window.__maxStatusInFlight||0,window.__statusInFlight);const selection=window.__lastSelected??1;await new Promise(r=>setTimeout(r,1900));window.__statusInFlight--;return {connected:true,selection,').replace('mixed_port:7890,message:null,session_invalid:window.__sessionInvalid??null,preparing_tun:false,installing_update:false,protection_confirmed:true,exit_verified:null,exit_probe_error:null};','mixed_port:7890,message:null,session_invalid:window.__sessionInvalid??null,preparing_tun:false,installing_update:false,protection_confirmed:true,exit_verified:null,exit_probe_error:null};}')
            page.add_init_script(slow)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            page.clock.run_for(2200)
            expect(page.locator(".connection-focus .status-chip")).to_have_text("已连接")
            expect(page.locator(".connect-button")).to_be_enabled()
            page.clock.run_for(2100)
            assert page.evaluate("window.__maxStatusInFlight")==1
            # Select during an in-flight poll; prior snapshot cannot win, and
            # post-action read must return the actual new node.
            page.locator(".desktop-nav button").nth(1).click()
            page.locator(".node-row").nth(1).locator(".node-option").click()
            page.clock.run_for(4500)
            expect(page.locator(".node-row").nth(1).locator(".node-option")).to_have_attribute("aria-pressed","true")
            assert page.evaluate("window.__maxStatusInFlight")==1
            page.close()

            # Real display aliases and flags beyond the original five:
            # explicit country names beat conflicting short prefixes, while
            # mixed country names are not guessed.
            page=browser.new_page(viewport={"width":720,"height":560},color_scheme="light",locale="zh-CN")
            node_fixture=SCRIPT.replace('case "restore_session":return {nodes,','case "restore_session":return {nodes:[...nodes,{id:4,name:"韩国01",protocol:"vless",tags:[]},{id:5,name:"德国01",protocol:"vless",tags:[]},{id:6,name:"HK-台湾01",protocol:"vless",tags:[]},{id:7,name:"印度尼西亚01",protocol:"vless",tags:[]},{id:8,name:"香港至日本",protocol:"vless",tags:[]},{id:9,name:"🇬🇧 01",protocol:"vless",tags:[]},{id:10,name:"FR02",protocol:"vless",tags:[]}],').replace('delay_ms:88,error:null','delay_ms:id===1?150:id===5?190:88,error:null')
            page.add_init_script(node_fixture)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            page.locator(".desktop-nav button").nth(1).click()
            expect(page.locator(".node-row")).to_have_count(10)
            for name in ["韩国01","德国01","HK-台湾01","印度尼西亚01","🇬🇧 01","FR02"]:
                row=page.locator(".node-row").filter(has_text=name)
                expect(row.locator("img.node-flag")).to_be_visible()
                assert row.locator("img.node-flag").evaluate("(e)=>e.complete&&e.naturalWidth>0")
            expect(page.locator(".node-row").filter(has_text="香港至日本").locator(".flag-neutral")).to_be_visible()
            expect(page.locator(".node-row").filter(has_text="HK-台湾01")).to_contain_text("Taiwan")
            expect(page.locator(".node-row").filter(has_text="印度尼西亚01")).to_contain_text("Indonesia")
            search=page.locator(".nodes-view .search-field input")
            for query in ["Hong Kong","south korea","DE","Indonesia"]:
                search.fill(query)
                expect(page.locator(".node-row")).to_have_count(1)
            search.fill("")
            geometry(page,"expanded region list")
            page.locator(".node-row").filter(has_text="德国01").locator(".node-delay").click()
            expect(page.locator(".node-row").filter(has_text="德国01").locator(".node-probe-result")).to_have_attribute("class","node-probe-result fast")
            page.locator(".node-row").first.locator(".node-delay").click()
            expect(page.locator(".node-row").first.locator(".node-probe-result")).to_have_attribute("class","node-probe-result fair")
            page.locator(".desktop-nav button").nth(0).click()
            page.get_by_role("button",name="展开连接信息",exact=True).click()
            expect(page.locator(".node-summary .delay-badge")).to_have_attribute("class","delay-badge fair")
            assert page.locator(".node-summary .delay-badge svg rect").evaluate_all("(els)=>els.map(e=>e.getAttribute('opacity'))")==["1","1","0.25"]
            page.close()

            # Closing one set of unpaid orders must not silence a later
            # order (including a replacement with the same pending count).
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.clock.install()
            order_fixture=SCRIPT.replace('case "orders":return [','case "orders":return window.__orders||[').replace('trade_no:"QA-ORDER-001",plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:3','trade_no:"QA-ORDER-001",plan_id:1,plan:{name:"标准套餐"},period:"month_price",status:0',1)
            page.add_init_script(order_fixture)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            pending=page.locator(".home-banner").filter(has_text="未支付订单")
            expect(pending).to_contain_text("有 1 笔未支付订单")
            pending.get_by_role("button",name="关闭",exact=True).click()
            page.clock.run_for(30050)
            expect(pending).to_have_count(0)
            page.evaluate('window.__orders=[{status:0,trade_no:"QA-NEW"}]')
            page.clock.run_for(30050)
            expect(pending).to_contain_text("有 1 笔未支付订单")
            pending.get_by_role("button",name="关闭",exact=True).click()
            page.evaluate('window.__orders=[{status:0,trade_no:"QA-NEW"},{status:0,trade_no:"QA-NEWER"}]')
            page.clock.run_for(30050)
            expect(pending).to_contain_text("有 2 笔未支付订单")
            page.close()
            # Runtime revocation is emitted by native only for the exact
            # backend authentication response; a transport failure is not logout.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.clock.install()
            page.add_init_script(SCRIPT.replace("connected:true,selection:1","connected:!window.__sessionInvalid,selection:1"))
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            expect(page.locator(".desktop-nav")).to_be_visible()
            page.evaluate("window.__authTransportFail=true")
            page.clock.run_for(60100)
            expect(page.locator(".desktop-nav")).to_be_visible()
            assert page.evaluate("window.__authChecks")>=1
            page.evaluate("window.__authTransportFail=false;window.__authRevoke=true")
            page.clock.run_for(60100)
            expect(page.get_by_role("heading",name="登录",exact=True)).to_be_visible()
            expect(page.get_by_text("登录会话已失效，请重新登录",exact=True)).to_be_visible()
            expect(page.locator(".desktop-nav")).to_have_count(0)
            page.close()

            # Entitlement changes while connected cannot replace the active
            # node ID mapping. On disconnect refresh exactly once; a network
            # failure retains data but prevents reconnect until explicit retry.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            page.clock.install()
            ent=SCRIPT.replace("connected:true,selection:1","connected:window.__connected??true,selection:window.__refreshCalls===2?7:1").replace('case "account":return acc;','case "account":return {...acc,plan_id:window.__planId??acc.plan_id};')
            page.add_init_script(ent)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            expect(page.get_by_text("203.0.113.24",exact=True)).to_be_visible()
            page.evaluate('window.__planId=2;window.__freshNodes=[{id:7,name:"新套餐节点",protocol:"vless",tags:[]}];window.__refreshFail=true')
            page.clock.fast_forward(300100)
            expect(page.locator(".home-banner").filter(has_text="订阅权益已变化，断开后刷新节点")).to_be_visible()
            assert page.evaluate("window.__refreshCalls||0")==0
            page.evaluate("window.__connected=false")
            page.clock.run_for(3200)
            expect(page.locator(".home-banner").filter(has_text="节点同步失败，请重试")).to_be_visible()
            assert page.evaluate("window.__refreshCalls")==1
            expect(page.locator(".connect-button")).to_be_disabled()
            page.clock.run_for(6000)
            assert page.evaluate("window.__refreshCalls")==1
            page.evaluate("window.__refreshFail=false")
            page.locator(".home-banner").filter(has_text="节点同步失败").get_by_role("button",name="重试",exact=True).click()
            page.clock.run_for(100)
            expect(page.locator(".dock-node")).to_contain_text("新套餐节点")
            assert page.evaluate("window.__refreshCalls")==2
            expect(page.locator(".connect-button")).to_be_enabled()
            page.close()

            # Signed feature gates control the actual entries; no fake shop
            # or unsupported knowledge page is introduced.
            page=browser.new_page(viewport={"width":960,"height":680},color_scheme="light",locale="zh-CN")
            gates=SCRIPT.replace('const features={shop:true,invite:true,wallet:true,orders:true,traffic:true,tickets:true,gift_card:true,online_devices:false,telegram:true};','const features={shop:false,invite:false,wallet:false,orders:false,traffic:false,tickets:false,gift_card:false,online_devices:false,telegram:false};').replace('case "invite_info":return','case "invite_info":window.__forbiddenInvite=true;return')
            page.add_init_script(gates)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            expect(page.locator(".desktop-nav").get_by_role("button",name="套餐",exact=True)).to_have_count(0)
            page.locator(".desktop-nav").get_by_role("button",name="账户",exact=True).click()
            for label in ["订单记录","工单支持","邀请好友","Telegram 通知","流量明细","充值","提现","划转"]:
                expect(page.locator(".account-view").get_by_role("button",name=label,exact=True)).to_have_count(0)
            assert not page.evaluate("window.__forbiddenInvite||false")
            page.close()
            browser.close()
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=3)

if __name__=="__main__":
    main()
