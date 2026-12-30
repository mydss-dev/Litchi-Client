"""Actual renderer with synthetic IPC; no server login, user data or network changes.

Run against freshly built desktop/dist (or an isolated local Vite URL via
LITCHI_QA_URL). The real-backend contract remains separately covered by Rust CI.
"""
import os
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
from pathlib import Path

from playwright.sync_api import sync_playwright, expect
from visual_fixture import SCRIPT, browser_path

ROOT = Path(__file__).resolve().parents[1]
PATCH = r"""
(() => {
  const q=window.__qa={calls:[],closed:false,configFail:true,reminderFail:true,popupCalls:0,trafficFail:false};
  const original=window.__TAURI_INTERNALS__.invoke;
  const now=Math.floor(Date.now()/1000);
  const ticket=()=>({id:18,subject:"QA lifecycle",level:1,status:q.closed?1:0,reply_status:q.closed?1:0,updated_at:now+(q.closed?10:0),message:[{id:1,is_me:true,message:"QA body",images:[],linked_images:[],created_at:now}]});
  window.__TAURI_INTERNALS__.invoke=async(command,args={})=>{
    q.calls.push(command);
    switch(command){
      case "popup_notice": if(++q.popupCalls===1)throw Error("QA temporary popup error");return null;
      case "ticket_image_enabled": if(q.configFail)throw Error("QA image config unavailable");return true;
      case "tickets":return [{...ticket(),message:null}];
      case "ticket_detail":return ticket();
      case "account_reminders":if(q.reminderFail)throw Error("QA reminder network failure");return {remind_expire:true,remind_traffic:false};
      case "traffic_records":if(q.trafficFail)throw Error("QA traffic failure");return [{u:128000,d:550000,record_at:now,server_rate:1}];
      case "check_session":return;
      case "restore_session":return {...await original(command,args),features:{shop:true,invite:true,wallet:true,orders:true,traffic:true,tickets:true,gift_card:true,online_devices:false,telegram:true}};
      default:return original(command,args);
    }
  };
})();
"""


def main():
    server = None
    url = os.environ.get("LITCHI_QA_URL")
    if not url:
        server = ThreadingHTTPServer(("127.0.0.1", 0), partial(SimpleHTTPRequestHandler, directory=Path(os.environ.get("LITCHI_QA_DIST",ROOT / "dist"))))
        Thread(target=server.serve_forever, daemon=True).start()
        url = f"http://127.0.0.1:{server.server_port}"
    try:
        with sync_playwright() as p:
            browser=p.chromium.launch(executable_path=browser_path(),headless=True)
            page=browser.new_page(viewport={"width":960,"height":680},locale="zh-CN")
            errors=[]
            page.on("pageerror",lambda error:errors.append(str(error)))
            page.add_init_script(SCRIPT + PATCH)
            page.goto(url)
            nav=page.get_by_role("navigation",name="主导航")
            expect(nav).to_be_visible()
            # Login popup failure gets a real retry control; null is a valid result.
            popup_error=page.locator(".notice").filter(has_text="QA temporary popup error")
            expect(popup_error).to_be_visible()
            popup_error.get_by_role("button",name="重试",exact=True).click()
            expect(popup_error).to_have_count(0)
            assert page.evaluate("window.__qa.popupCalls") == 2

            def account_section(name):
                nav.get_by_role("button",name="账户",exact=True).click()
                page.evaluate("window.__qa.calls=[]")
                page.get_by_role("button",name=name,exact=True).click()

            # A broken image setting must not blank the authenticated list.
            account_section("工单支持")
            row=page.get_by_role("button",name="QA lifecycle",exact=False)
            expect(row).to_be_visible()
            expect(page.get_by_role("button",name="新建工单",exact=True)).to_be_disabled()
            row.click()
            dialog=page.get_by_role("dialog",name="工单会话")
            expect(dialog.get_by_text("QA body",exact=True)).to_be_visible()
            expect(dialog.get_by_text("QA image config unavailable",exact=False)).to_be_visible()
            # Simulate the real backend closing a ticket in another session.
            page.evaluate("window.__qa.closed=true")
            expect(dialog.get_by_text("已关闭",exact=True)).to_be_visible(timeout=22000)
            dialog.get_by_role("button",name="关闭",exact=True).click()
            expect(row.get_by_text("已关闭",exact=True)).to_be_visible()
            expect(page.get_by_role("button",name="新建工单",exact=True)).to_be_enabled()
            page.evaluate("window.__qa.calls=[]")
            page.get_by_role("button",name="刷新",exact=True).click()
            page.wait_for_function("window.__qa.calls.includes('ticket_detail') && window.__qa.calls.includes('tickets')")

            # Security pages invoke only their relevant backend reads.
            account_section("Telegram 通知")
            expect(page.get_by_text("@Litchi_QA_bot",exact=True)).to_be_visible()
            calls=page.evaluate("window.__qa.calls")
            assert "telegram_status" in calls and not any(c in calls for c in ("account_reminders","account_sessions","traffic_records")),calls

            account_section("账户偏好")
            prefs=page.get_by_role("dialog",name="账户偏好")
            expect(prefs.get_by_text("QA reminder network failure",exact=False)).to_be_visible()
            page.evaluate("window.__qa.reminderFail=false")
            prefs.get_by_role("button",name="重试",exact=True).click()
            expect(prefs.get_by_role("switch").first).to_be_checked()
            expect(prefs.get_by_text("QA reminder network failure",exact=False)).to_have_count(0)
            prefs.get_by_role("button",name="关闭",exact=True).click()

            account_section("流量明细")
            expect(page.get_by_text("本月流量记录",exact=True)).to_be_visible()
            expect(page.locator(".traffic-table tbody tr")).to_have_count(1)
            page.evaluate("window.__qa.trafficFail=true")
            page.get_by_role("button",name="刷新",exact=True).click()
            expect(page.get_by_text("QA traffic failure",exact=False)).to_be_visible()
            expect(page.locator(".traffic-table tbody tr")).to_have_count(0)
            page.evaluate("window.__qa.trafficFail=false")
            page.get_by_role("button",name="重试",exact=True).click()
            expect(page.locator(".traffic-table tbody tr")).to_have_count(1)
            assert not errors,errors
            browser.close()
    finally:
        if server:
            server.shutdown()
    print("security/support lifecycle fixture passed")


if __name__=="__main__":
    main()
