"""Actual renderer test of approved shared palette, desktop preferences and price comparison."""
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from playwright.sync_api import sync_playwright, expect
from visual_fixture import ROOT, SCRIPT, QuietHandler, browser_path, geometry

def main():
    server=ThreadingHTTPServer(("127.0.0.1",0),partial(QuietHandler,directory=ROOT/"dist"))
    Thread(target=server.serve_forever,daemon=True).start()
    url=f"http://127.0.0.1:{server.server_port}"
    try:
        with sync_playwright() as p:
            browser=p.chromium.launch(executable_path=browser_path(),headless=True,args=["--no-sandbox"])
            for platform,w,h in [("windows",960,680),("macos",960,680),("android",393,852)]:
                page=browser.new_page(viewport={"width":w,"height":h},locale="zh-CN",color_scheme="light")
                page.add_init_script(SCRIPT.replace('case "notices":return {data:[],total:0};','case "notices":return {data:[{id:42,title:"QA notice",content:"QA notice body",img_url:null,created_at:now,tags:[]}],total:1};')+f'''
                const orig=window.__TAURI_INTERNALS__.invoke;
                window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{{
                   const r=await orig(cmd,args);
                   if(cmd==="status")return {{...r,platform:"{platform}"}};
                   return r;
                }};
                ''')
                page.route("**/*",lambda r:r.continue_() if r.request.url.startswith(url+"/") else r.abort())
                page.goto(url,wait_until="networkidle")
                expect(page.locator(".connect-button")).to_be_visible()
                assert page.locator(".connect-button").evaluate("(e)=>getComputedStyle(e).backgroundColor")=="rgb(19, 126, 75)"
                assert page.locator(".app-sidebar button[aria-current=page]").evaluate("(e)=>getComputedStyle(e).backgroundColor")=="rgb(238, 236, 255)"
                page.get_by_role("button",name="通知",exact=True).click()
                expect(page.locator(".notice-dropdown-panel")).to_be_visible()
                page.locator(".notice-dropdown-panel").get_by_role("button",name="QA notice",exact=False).click()
                notice=page.get_by_role("dialog",name="公告")
                expect(notice.get_by_text("QA notice body")).to_be_visible()
                notice.get_by_role("button",name="关闭",exact=True).click()
                if platform!="android":
                    lang=page.locator(".quick-prefs").get_by_role("button",name="语言",exact=True)
                    expect(lang).to_contain_text("CN 简体中文")
                    lang.click()
                    menu=page.get_by_role("menu",name="语言")
                    expect(menu).to_be_visible()
                    lang.press("ArrowDown"); lang.press("Escape"); expect(menu).to_have_count(0)
                    lang.click(); menu.get_by_role("menuitemradio",name="EN English").click()
                    page.wait_for_function("document.documentElement.lang==='en-US'")
                    lang=page.locator(".quick-prefs").get_by_role("button",name="Language",exact=True)
                    expect(lang).to_contain_text("EN English")
                    lang.click(); page.get_by_role("menu",name="Language").get_by_role("menuitemradio",name="CN 简体中文").click()
                    page.wait_for_function("document.documentElement.lang==='zh-CN'")
                    page.locator(".quick-prefs").get_by_role("button",name="主题",exact=True).click()
                    page.get_by_role("menu",name="主题").get_by_role("menuitemradio",name="深色",exact=True).click()
                    page.wait_for_function("document.documentElement.dataset.theme==='dark'")
                    assert page.locator(".connect-button").evaluate("(e)=>getComputedStyle(e).backgroundColor")=="rgb(63, 214, 140)"
                    page.locator(".quick-prefs").get_by_role("button",name="主题",exact=True).click()
                    page.get_by_role("menu",name="主题").get_by_role("menuitemradio",name="浅色",exact=True).click()
                    page.wait_for_function("document.documentElement.dataset.theme==='light'")
                    assert page.locator(".window-actions").count()==(1 if platform=="windows" else 0)
                else: expect(page.locator(".quick-prefs")).to_have_count(0)
                page.locator(".desktop-nav").get_by_role("button",name="套餐",exact=True).click()
                expect(page.locator(".plan-price strong")).to_have_text("¥15.00")
                page.locator(".plan-comparison").get_by_role("button",name="年付",exact=True).click()
                expect(page.locator(".plan-price strong")).to_have_text("¥120.00")
                page.get_by_role("button",name="选择套餐",exact=True).click()
                dlg=page.get_by_role("dialog",name="购买套餐")
                expect(dlg.locator(".period[aria-pressed=true]")).to_contain_text("年付")
                expect(dlg.locator(".purchase-total strong")).to_have_text("¥120.00")
                dlg.get_by_role("button",name="关闭",exact=True).click()
                geometry(page,platform+" new theme")
                page.close()
                print(platform,"palette and price comparison PASS",flush=True)
            browser.close()
    finally: server.shutdown();server.server_close()
if __name__=="__main__":main()
