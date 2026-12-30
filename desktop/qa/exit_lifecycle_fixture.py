"""Actual renderer, synthetic IPC: ongoing exit verification, no network changes."""
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
from visual_fixture import SCRIPT, QuietHandler, browser_path

ROOT=Path(__file__).resolve().parents[1]
PATCH=r"""
(() => {
 const q=window.__exitQA={calls:0,active:0,max:0,fail:false,delay:0,node:1,revision:0,connected:true};
 const original=window.__TAURI_INTERNALS__.invoke;
 window.__TAURI_INTERNALS__.invoke=async(command,args={})=>{
   if(command==="status"){
     const status=await original(command,args);
     // Native verification still has the last successful snapshot until next probe.
     return {...status,connected:q.connected,selection:q.node,exit_revision:q.revision,exit_verified:true};
   }
   if(command==="exit_information"){
     const node=q.node,fail=q.fail,delay=q.delay;
     ++q.calls;++q.active;q.max=Math.max(q.max,q.active);
     try{
       if(delay)await new Promise(r=>setTimeout(r,delay));
       if(fail)throw Error("QA downstream path unavailable");
       return {ipv4:node===1?"203.0.113.24":"203.0.113.25",ipv6:null,country:"HK",region:null,city:null,ipv4_error:null,ipv6_error:"QA IPv6 unavailable",location_error:null};
     }finally{--q.active;}
   }
   return original(command,args);
 };
})();
"""

def main():
    server=ThreadingHTTPServer(("127.0.0.1",0),partial(QuietHandler,directory=ROOT/"dist"))
    Thread(target=server.serve_forever,daemon=True).start()
    url=f"http://127.0.0.1:{server.server_port}"
    try:
        with sync_playwright() as p:
            browser=p.chromium.launch(executable_path=browser_path(),headless=True)
            page=browser.new_page(viewport={"width":960,"height":680},locale="zh-CN")
            page.clock.install()
            errors=[]
            page.on("pageerror",lambda err:errors.append(str(err)))
            page.add_init_script(SCRIPT+PATCH)
            page.route("**/*",lambda route:route.continue_() if route.request.url.startswith(url+"/") else route.abort())
            page.goto(url,wait_until="networkidle")
            chip=page.locator(".connection-focus .status-chip")
            expect(chip).to_have_text("已连接")
            expect(page.get_by_text("203.0.113.24",exact=True)).to_be_visible()
            assert page.evaluate("window.__exitQA.calls")==1
            # Same process, same selected node, local status healthy, but real egress fails.
            page.evaluate("window.__exitQA.fail=true")
            page.clock.fast_forward(121000)
            expect(chip).to_have_text("出口检测失败",timeout=5000)
            expect(page.get_by_text("203.0.113.24",exact=True)).to_have_count(0)
            assert page.evaluate("window.__exitQA.calls")==2
            assert page.evaluate("window.__exitQA.max")==1
            # Recover without reconnecting or requiring a manual retry.
            page.evaluate("window.__exitQA.fail=false")
            page.clock.fast_forward(31000)
            expect(chip).to_have_text("已连接")
            expect(page.get_by_text("203.0.113.24",exact=True)).to_be_visible()
            assert page.evaluate("window.__exitQA.calls")==3
            # Switch while a delayed probe is running; discard the old result.
            page.evaluate("window.__exitQA.delay=5000")
            page.get_by_role("button",name="刷新出口信息").click()
            page.wait_for_function("window.__exitQA.active===1")
            page.evaluate("window.__exitQA.node=2;window.__exitQA.revision++;window.__exitQA.delay=0")
            page.clock.run_for(2000)
            expect(chip).to_have_text("出口检测中")
            expect(page.get_by_text("203.0.113.24",exact=True)).to_have_count(0)
            page.clock.run_for(5000)
            expect(page.get_by_text("203.0.113.25",exact=True)).to_be_visible()
            expect(chip).to_have_text("已连接")
            assert page.evaluate("window.__exitQA.max")==1
            # Disconnect must end the timer and ignore any old request.
            page.evaluate("window.__exitQA.connected=false;window.__exitQA.revision++")
            page.clock.run_for(2000)
            expect(chip).to_have_text("未连接")
            calls=page.evaluate("window.__exitQA.calls")
            page.clock.fast_forward(121000)
            assert page.evaluate("window.__exitQA.calls")==calls
            assert not errors,errors
            browser.close()
    finally:
        server.shutdown()
        server.server_close()
    print("exit lifecycle fixture passed")

if __name__=="__main__":
    main()
