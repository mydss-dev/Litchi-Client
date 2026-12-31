"""Actual renderer; synthetic IPC for ticket and order lifecycle regression."""
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from playwright.sync_api import sync_playwright, expect
from visual_fixture import ROOT, SCRIPT, QuietHandler, browser_path
PATCH=r'''(() => {
 const q=window.__audit2={tickets:[18],failList:false,failDetail:false,replies:[],replyUncertain:false,payment:false,extraOrder:false,checkoutCalls:[]};
 const original=window.__TAURI_INTERNALS__.invoke;
 const now=Math.floor(Date.now()/1000);
 const ticket=id=>({id,subject:'QA ticket '+id,level:1,status:0,reply_status:0,updated_at:now,message:[{id:1,is_me:true,message:'QA message '+id,images:[],linked_images:[],created_at:now}]});
 window.__TAURI_INTERNALS__.invoke=async(cmd,args={})=>{
  if(q.payment&&cmd==='orders'){const first={...(await original(cmd,args))[0],status:0,paid_at:null};return q.extraOrder?[first,{...first,trade_no:'QA-ORDER-002'}]:[first];}
  if(q.payment&&cmd==='order_detail')return {...await original(cmd,args),status:0,paid_at:null};
  if(q.payment&&cmd==='payment_methods')return [{id:1,name:'QA Pay A',handling_fee_fixed:0,handling_fee_percent:0},{id:2,name:'QA Pay B',handling_fee_fixed:100,handling_fee_percent:0}];
  if(q.payment&&cmd==='checkout_order'){q.checkoutCalls.push(args);return {kind:'qr',value:'https://example.invalid/pay-a'};}
  if(cmd==='tickets'){if(q.failList)throw Error('QA list unavailable');return q.tickets.map(ticket);}
  if(cmd==='ticket_detail'){if(q.failDetail)throw Error('QA detail unavailable');return ticket(args.id);}
  if(cmd==='reply_ticket'){q.replies.push({id:args.id,message:args.message});if(q.replyUncertain)throw Error('工单操作结果未确认，请先刷新核对');return;}
  return original(cmd,args);
 };
})();'''
def main():
 server=ThreadingHTTPServer(('127.0.0.1',0),partial(QuietHandler,directory=ROOT/'dist'))
 Thread(target=server.serve_forever,daemon=True).start()
 url=f'http://127.0.0.1:{server.server_port}'
 try:
  with sync_playwright() as p:
   browser=p.chromium.launch(executable_path=browser_path(),headless=True,args=['--no-sandbox'])
   def fresh():
    page=browser.new_page(viewport={'width':960,'height':680},locale='zh-CN')
    page.add_init_script(SCRIPT+PATCH)
    page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort())
    page.goto(url,wait_until='networkidle')
    page.get_by_role('navigation',name='主导航').get_by_role('button',name='账户',exact=True).click()
    page.get_by_role('button',name='工单支持',exact=True).click()
    page.get_by_role('button',name='QA ticket 18').click()
    dialog=page.get_by_role('dialog',name='工单会话')
    expect(dialog.get_by_text('QA message 18')).to_be_visible()
    return page,dialog
   page,dialog=fresh()
   dialog.get_by_role('textbox',name='回复内容').fill('private draft for 18')
   page.evaluate('window.__audit2.tickets=[19]')
   # Wait for a real periodic list refresh and ensuing selection update.
   page.wait_for_timeout(17000)
   expect(dialog.get_by_text('QA message 18')).to_be_visible()
   expect(dialog.get_by_text('QA message 19')).to_have_count(0)
   expect(dialog.get_by_role('textbox',name='回复内容')).to_have_value('private draft for 18')
   expect(dialog.get_by_role('button',name='发送回复')).to_be_disabled()
   print('C1 PASS',flush=True)
   page.close()
   page,dialog=fresh()
   dialog.get_by_role('textbox',name='回复内容').fill('one reply only')
   page.evaluate('window.__audit2.replyUncertain=true')
   dialog.get_by_role('button',name='发送回复').click()
   expect(dialog.locator('p[role=alert]').filter(has_text='工单操作结果未确认，请先刷新核对')).to_be_visible()
   expect(dialog.get_by_role('button',name='发送回复')).to_be_disabled()
   expect(dialog.get_by_role('button',name='已核对，重新操作')).to_be_enabled()
   dialog.get_by_role('button',name='已核对，重新操作').click()
   expect(dialog.get_by_role('textbox',name='回复内容')).to_have_value('')
   assert page.evaluate('window.__audit2.replies.length')==1
   print('C2 PASS',flush=True)
   page.close()
   page=browser.new_page(viewport={'width':960,'height':680},locale='zh-CN')
   page.add_init_script(SCRIPT+PATCH+'window.__audit2.payment=true;')
   page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort())
   page.goto(url,wait_until='networkidle')
   page.get_by_role('navigation',name='主导航').get_by_role('button',name='账户',exact=True).click()
   page.get_by_role('button',name='订单记录',exact=True).click()
   page.get_by_role('button',name='继续支付',exact=True).click()
   payment=page.get_by_role('dialog',name='完成支付')
   payment.get_by_role('button',name='QA Pay A').click()
   payment.get_by_role('button',name='继续支付',exact=True).click()
   expect(payment.get_by_role('img',name='付款二维码')).to_be_visible()
   payment.get_by_role('button',name='QA Pay B').click()
   expect(payment.get_by_role('img',name='付款二维码')).to_have_count(0)
   assert page.evaluate('window.__audit2.checkoutCalls.length')==1
   print('C3 PASS',flush=True)
   page.close()
   page=browser.new_page(viewport={'width':960,'height':680},locale='zh-CN')
   page.clock.install()
   page.add_init_script(SCRIPT+PATCH+'window.__audit2.payment=true;')
   page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort())
   page.goto(url,wait_until='networkidle')
   banner=page.locator('.home-banner').filter(has_text='未支付订单')
   expect(banner).to_contain_text('1 笔')
   banner.get_by_role('button',name='关闭').click()
   expect(banner).to_have_count(0)
   page.evaluate('window.__audit2.extraOrder=true')
   page.clock.fast_forward(31000)
   expect(banner).to_contain_text('2 笔')
   print('Preserved total unpaid count PASS',flush=True)
   page.close();browser.close()
 finally:server.shutdown()
if __name__=='__main__':main()
