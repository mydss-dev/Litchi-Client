"""Actual renderer, synthetic IPC only. No real account/connection/order mutation."""
import os
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from playwright.sync_api import sync_playwright, expect
from visual_fixture import ROOT, SCRIPT, QuietHandler, browser_path
PATCH=r'''(() => {const original=window.__TAURI_INTERNALS__.invoke;const q=window.qa={accountFail:false,connectCalls:0,resetCalls:0,createCalls:0};window.__TAURI_INTERNALS__.invoke=async(cmd,args={})=>{if(cmd==='status')return {...await original(cmd,args),connected:false,mode:null,traffic:null,mixed_port:null};if(cmd==='account'&&q.accountFail)throw Error('QA account unavailable');if(cmd==='connect'){q.connectCalls++;return;}if(cmd==='reset_subscription'){q.resetCalls++;return {confirmed:false,nodes:[],reset_error:'QA response lost',node_error:null};}if(cmd==='create_order'){q.createCalls++;throw Error('请求结果未确认，请先核对订单后再操作');}return original(cmd,args);};})();'''
def main():
 server=ThreadingHTTPServer(('127.0.0.1',0),partial(QuietHandler,directory=ROOT/'dist'));Thread(target=server.serve_forever,daemon=True).start();url=f'http://127.0.0.1:{server.server_port}'
 try:
  with sync_playwright() as p:
   b=p.chromium.launch(executable_path=browser_path(),headless=True,args=['--no-sandbox','--disable-dev-shm-usage'])
   platform=os.environ.get('LITCHI_QA_PLATFORM', 'windows')
   assert platform in ('windows','macos')
   patch=PATCH.replace('connected:false,mode:null',f'platform:"{platform}",connected:false,mode:null')
   def fresh(extra=''):
    page=b.new_page(viewport={'width':960,'height':680},locale='zh-CN');page.add_init_script(SCRIPT+patch+extra);page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort());page.goto(url,wait_until='networkidle');return page
   page=fresh('window.qa.accountFail=true;');c=page.locator('.connect-button');expect(page.locator('.home-banner').filter(has_text='账户权益未确认')).to_be_visible();expect(c).to_be_disabled();assert page.evaluate('qa.connectCalls')==0;page.evaluate('qa.accountFail=false');page.locator('.home-banner').filter(has_text='账户权益未确认').get_by_role('button',name='重试').click();expect(c).to_be_enabled();c.click();assert page.evaluate('qa.connectCalls')==1;print('D1 PASS',flush=True);page.close()
   page=fresh();nav=page.get_by_role('navigation');nav.get_by_role('button',name='账户',exact=True).click();page.get_by_role('button',name='账户偏好').click();d=page.get_by_role('dialog',name='账户偏好');d.get_by_role('button',name='重置订阅',exact=True).click();d.get_by_role('button',name='确认重置',exact=True).click();expect(d.get_by_text('QA response lost',exact=False)).to_be_visible();expect(d.get_by_role('button',name='重置订阅',exact=True)).to_be_disabled();assert page.evaluate('qa.resetCalls')==1;d.get_by_role('button',name='关闭',exact=True).click();page.get_by_role('button',name='账户偏好').click();expect(d.get_by_role('button',name='重置订阅',exact=True)).to_be_disabled();d.get_by_role('button',name='已核对，重新操作').click();expect(d.get_by_role('button',name='重置订阅',exact=True)).to_be_enabled();assert page.evaluate('qa.resetCalls')==1;print('D2 PASS',flush=True);page.close()
   page=fresh();page.get_by_role('navigation').get_by_role('button',name='套餐',exact=True).click();page.get_by_role('button',name='选择套餐',exact=True).click();d=page.get_by_role('dialog',name='购买套餐');c=d.get_by_role('button',name='确认创建订单');c.click();expect(d.get_by_text('请求结果未确认，请先核对订单后再操作',exact=False)).to_be_visible();expect(c).to_be_disabled();assert page.evaluate('qa.createCalls')==1;d.get_by_role('button',name='重试').click();expect(c).to_be_disabled();d.get_by_role('button',name='查看订单',exact=True).click();expect(d).to_have_count(0);expect(page.get_by_text('QA-ORDER-001',exact=True)).to_be_visible();page.get_by_role('button',name='已核对，重新操作').click();page.get_by_role('navigation').get_by_role('button',name='套餐',exact=True).click();expect(page.get_by_role('button',name='选择套餐',exact=True)).to_be_enabled();assert page.evaluate('qa.createCalls')==1;print('D3 PASS',flush=True);page.close();b.close()
 finally:server.shutdown();server.server_close()
if __name__=='__main__':main()
