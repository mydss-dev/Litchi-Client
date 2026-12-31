"""Actual renderer platform layout regression; synthetic IPC, not native VPN."""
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
            for platform,width,height,ua in [
                ("android",320,568,"Mozilla/5.0 (Linux; Android 11; Compact) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36"),
                ("android",360,740,"Mozilla/5.0 (Linux; Android 15; Pixel) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36"),
                ("android",390,844,"Mozilla/5.0 (Linux; Android 15; Pixel) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36"),
                ("android",412,915,"Mozilla/5.0 (Linux; Android 15; Pixel) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36"),
                ("android",740,360,"Mozilla/5.0 (Linux; Android 15; Pixel) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36"),
                ("android",768,1024,"Mozilla/5.0 (Linux; Android 15; Tablet) AppleWebKit/537.36 Chrome/140 Safari/537.36"),
                ("macos",960,680,"Mozilla/5.0 (Macintosh; Intel Mac OS X 14_6) AppleWebKit/605.1.15 Safari/605.1.15")
            ]:
                for theme in ["light","dark"]:
                    page=browser.new_page(viewport={"width":width,"height":height},user_agent=ua,locale="zh-CN",color_scheme=theme)
                    patch='window.__calls=[];const invoke=window.__TAURI_INTERNALS__.invoke;window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{window.__calls.push(cmd);const result=await invoke(cmd,args);if(cmd==="status")return {...result,platform:"'+platform+'",mode:"'+("tun" if platform=="android" else "system")+'",mixed_port:'+("null" if platform=="android" else "7890")+',kill_switch:false,tun_available:'+("true" if platform=="android" else "false")+'};return result};'
                    page.add_init_script(SCRIPT+patch)
                    page.route("**/*",lambda r:r.continue_() if r.request.url.startswith(url+"/") else r.abort())
                    page.goto(url,wait_until="networkidle")
                    expect(page.locator(".window-titlebar")).to_have_count(0)
                    expect(page.get_by_text("203.0.113.24",exact=True)).to_be_visible()
                    geometry(page,f"{platform} {width} {theme} connection")
                    nav=page.get_by_role("navigation",name="主导航")
                    expect(nav.get_by_role("button")).to_have_count(4 if platform=="android" else 5)
                    nav.get_by_role("button",name="节点",exact=True).click()
                    geometry(page,f"{platform} nodes")
                    nav.get_by_role("button",name="套餐",exact=True).click()
                    geometry(page,f"{platform} plans")
                    nav.get_by_role("button",name="我的" if platform=="android" else "账户",exact=True).click()
                    geometry(page,f"{platform} account")
                    if platform=="android":
                        page.locator(".account-view").get_by_role("button",name="设置",exact=True).click()
                    else:
                        nav.get_by_role("button",name="设置",exact=True).click()
                    expect(page.locator(".settings-view")).to_be_visible()
                    expect(page.get_by_text("开机启动",exact=True)).to_have_count(0)
                    expect(page.get_by_text("断网保护",exact=True)).to_have_count(0)
                    assert not page.evaluate("window.__calls.includes('get_startup')")
                    if platform=="android":
                        assert not page.evaluate("window.__calls.includes('set_tray_locale')")
                        expect(page.get_by_text("系统代理修复",exact=True)).to_have_count(0)
                    geometry(page,f"{platform} settings")
                    if platform=="android":
                        # Emulate increased text scaling without changing
                        # geometry via browser zoom or suppressing font size.
                        page.evaluate("document.documentElement.style.fontSize='20px'")
                        geometry(page,f"{platform} enlarged settings")
                        nav.get_by_role("button",name="连接",exact=True).click()
                        geometry(page,f"{platform} enlarged connection")
                        nav.get_by_role("button",name="节点",exact=True).click()
                        geometry(page,f"{platform} enlarged nodes")
                        # Every primary navigation item must stay visible.
                        for btn in nav.get_by_role("button").all():
                            expect(btn).to_be_visible()
                            box=btn.bounding_box()
                            assert box and box["height"]>=48 and box["x"]>=0 and box["x"]+box["width"]<=width+1, box

                    print(f"PASS {platform} {width} {theme}",flush=True)
                    page.close()
            # Separate installed capability check: native availability is
            # authoritative. Portable Mac must not offer TUN; approved root
            # helper makes the same renderer's mode selector available.
            for available in [False, True]:
                page=browser.new_page(viewport={"width":960,"height":680},user_agent="Mozilla/5.0 (Macintosh; Intel Mac OS X 14_6) AppleWebKit/605.1.15 Safari/605.1.15",locale="zh-CN")
                patch="""window.__networkRequests=[];const invoke=window.__TAURI_INTERNALS__.invoke;window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
                    if(cmd==="switch_network"){window.__networkRequests.push(args);return;}
                    const result=await invoke(cmd,args);if(cmd==="status")return {...result,platform:"macos",mode:"system",kill_switch:false,tun_available:AVAILABLE};
                    return result};""".replace("AVAILABLE","true" if available else "false")
                page.add_init_script(SCRIPT+patch)
                page.route("**/*",lambda r:r.continue_() if r.request.url.startswith(url+"/") else r.abort())
                page.goto(url,wait_until="networkidle")
                expect(page.get_by_text("203.0.113.24",exact=True)).to_be_visible()
                dock=page.locator(".connection-dock")
                if not dock.locator(".connection-mode-grid").count():
                    dock.get_by_role("button").last.click()
                expect(dock.locator(".connection-mode-grid")).to_be_visible()
                tun=dock.get_by_text("TUN 模式",exact=True)
                if available:
                    expect(tun).to_be_visible()
                    tun.click()
                    page.wait_for_function("window.__networkRequests.length===1")
                    assert page.evaluate("window.__networkRequests[0]")=={"mode":"tun","killSwitch":False}
                else:
                    expect(tun).to_have_count(0)
                    expect(dock.get_by_text("系统代理",exact=True)).to_be_visible()
                geometry(page,f"macOS TUN available={available}")
                page.close()
            browser.close()
    finally:
        server.shutdown()
if __name__=="__main__":
    main()
