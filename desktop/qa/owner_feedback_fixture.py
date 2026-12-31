"""Owner screenshot regressions against actual renderer with synthetic IPC."""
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
            b=p.chromium.launch(executable_path=browser_path(),headless=True,args=["--no-sandbox"])
            for w,h,theme in [(880,640,"light"),(960,680,"dark"),(720,560,"light")]:
                page=b.new_page(viewport={"width":w,"height":h},color_scheme=theme,locale="zh-CN")
                fixture=SCRIPT.replace('case "catalog":return {currency,plans:[plan]};','case "catalog":return {currency,plans:[1,2,3].map(id=>({...plan,id,name:"Litchi Plan · "+id,half_year_price:6800,content:"🚀 精品中转线路 ⚡ 高峰时段稳定连接 🌐 多地区节点可选 📱 支持多平台客户端"}))};').replace('case "notices":return {data:[],total:0};','case "notices":return {data:[{id:42,title:"QA notice",content:"QA text",img_url:"https://example.invalid/notice.png",created_at:now,tags:[]}],total:6};').replace('case "popup_notice":return null;','case "popup_notice":return {id:42,title:"QA notice",content:"QA text",img_url:"https://example.invalid/notice.png",created_at:now,tags:[]};')
                patch='''window.__restoreGate=null;const orig=window.__TAURI_INTERNALS__.invoke;window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{if(cmd==="restore_session")await new Promise(r=>window.__restoreGate=r);return orig(cmd,args)}'''
                page.add_init_script(fixture+patch)
                page.route("**/*",lambda r:r.continue_() if r.request.url.startswith(url+"/") else r.abort())
                page.goto(url,wait_until="networkidle")
                mark=page.locator(".restore-mark")
                expect(mark).to_be_visible()
                box=mark.bounding_box()
                assert abs(box["x"]+box["width"]/2-w/2)<20 and box["y"]>h*.25,box
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-restore-{w}.png"))
                page.evaluate("window.__restoreGate()")
                popup=page.get_by_role("dialog",name="登录公告")
                expect(popup.locator(".notice-footer .secondary")).to_be_visible()
                expect(popup.get_by_text("QA text")).to_be_visible()
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-popup-{w}.png"))
                popup.get_by_role("button",name="关闭",exact=True).click()
                expect(page.locator(".notice-lane")).to_be_visible()
                expect(page.locator(".notice-dropdown")).to_have_count(0)
                page.locator(".notice-headline").click()
                dlg=page.get_by_role("dialog",name="公告")
                expect(dlg.get_by_text("QA text")).to_be_visible()
                dlg.get_by_role("button",name="全部公告").click()
                expect(dlg.get_by_role("button",name="下一页")).to_be_visible()
                dlg.get_by_role("button",name="关闭",exact=True).click()
                dock=page.locator(".dock-card")
                page.get_by_role("button",name="展开连接信息").click()
                expect(dock).to_be_visible()
                controls=dock.locator(".dock-controls").bounding_box()
                stats=dock.locator(".dock-stats").bounding_box()
                assert controls["x"]+controls["width"]<=stats["x"] and abs(controls["y"]-stats["y"])<2,(controls,stats)
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-home-{w}.png"))
                page.get_by_role("button",name="收起连接信息").click()
                expect(dock).to_have_count(0)
                page.get_by_role("button",name="展开连接信息").click()
                expect(dock).to_be_visible()
                nav=page.locator(".desktop-nav")
                nav.get_by_role("button",name="套餐").click()
                expect(page.locator(".plan-card")).to_have_count(3)
                if w>=880: assert page.locator(".plan-card").first.bounding_box()["y"]==page.locator(".plan-card").nth(2).bounding_box()["y"]
                expect(page.locator(".plan-feature-list li")).to_have_count(12)
                pill=page.locator(".plan-comparison").get_by_role("button",name="半年付")
                expect(pill).to_be_visible()
                assert pill.evaluate("(e)=>getComputedStyle(e).whiteSpace")=="nowrap"
                pill.click();expect(page.locator(".plan-price strong").first).to_have_text("¥68.00")
                geometry(page,"plans")
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-plans-{w}.png"))
                nav.get_by_role("button",name="节点").click()
                expect(page.locator(".page-actions").get_by_role("button",name="全部测速")).to_be_visible()
                geometry(page,"nodes")
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-nodes-{w}.png"))
                nav.get_by_role("button",name="设置").click()
                expect(page.locator(".settings-appearance")).to_have_count(0)
                expect(page.locator(".settings-network").get_by_text("连接模式")).to_have_count(0)
                assert page.locator(".settings-network").bounding_box()["height"]<200
                geometry(page,"settings")
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-settings-{w}.png"))
                nav.get_by_role("button",name="账户").click()
                expect(page.locator(".avatar svg")).to_be_visible()
                expect(page.locator(".account-plan-actions .text-link")).to_be_visible()
                expect(page.locator(".wallet-actions .text-link")).to_have_count(2)
                expect(page.locator(".account-exit .service-exit")).to_be_visible()
                page.screenshot(path=str(ROOT/"qa"/"visual-output"/f"litchi-account-{w}.png"))
                page.get_by_role("button",name="工单支持").click()
                expect(page.get_by_role("button",name="公告",exact=True)).to_have_count(0)
                page.close()
                print(w,h,theme,"owner feedback PASS",flush=True)
            b.close()
    finally:server.shutdown();server.server_close()
if __name__=="__main__":main()
