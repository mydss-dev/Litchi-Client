"""Measured geometry from the Android-only original Ardot contract.
Synthetic IPC, actual renderer. Native emulator acceptance remains distinct.
"""
import json
from pathlib import Path
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from playwright.sync_api import sync_playwright, expect
from visual_fixture import ROOT, SCRIPT, QuietHandler, browser_path, geometry

def main():
    c=json.loads((ROOT/'qa/android-ardot-contract.json').read_text(encoding='utf-8'))
    server=ThreadingHTTPServer(('127.0.0.1',0),partial(QuietHandler,directory=ROOT/'dist'))
    Thread(target=server.serve_forever,daemon=True).start()
    url=f'http://127.0.0.1:{server.server_port}'
    try:
        with sync_playwright() as p:
            b=p.chromium.launch(executable_path=browser_path(),headless=True,args=['--no-sandbox'])
            for width,height in [(393,852),(320,568),(740,360)]:
                page=b.new_page(viewport={'width':width,'height':height},locale='zh-CN',user_agent='Mozilla/5.0 (Linux; Android 15; Pixel) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36')
                patch='const original=window.__TAURI_INTERNALS__.invoke;window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{const result=await original(cmd,args);return cmd==="status"?{...result,platform:"android",mode:"tun",mixed_port:null,kill_switch:false}:result}'
                page.add_init_script(SCRIPT+patch);page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort());page.goto(url,wait_until='networkidle')
                nav=page.locator('.desktop-nav');button=page.locator('.connect-button');card=page.locator('.mobile-map-node');expect(card).to_be_visible();expect(button).to_be_visible();expect(page.get_by_text('203.0.113.24',exact=True)).to_be_visible();geometry(page,f'Android {width} measured home')
                if width==393:
                    box=nav.bounding_box(); assert box and abs(box['width']-(width-2*c['nav']['inset']))<=1,box
                    assert box['height']>=c['nav']['height'],box
                    mapbox=card.bounding_box(); assert mapbox and abs(mapbox['width']-(width-2*c['pageInset']))<=1 and mapbox['height']>=c['home']['mapHeight'],mapbox
                    assert button.bounding_box()['height']>=c['home']['connectHeight']
                    assert card.evaluate('(el)=>parseFloat(getComputedStyle(el).borderRadius)')==c['home']['mapRadius']
                    assert button.evaluate('(el)=>parseFloat(getComputedStyle(el).borderRadius)')==c['home']['connectRadius']
                card.click();expect(page.locator('.node-list')).to_be_visible();geometry(page,f'Android {width} measured nodes');page.close()
            b.close()
    finally:server.shutdown();server.server_close()
    print('Android measured geometry PASS')
if __name__=='__main__':main()