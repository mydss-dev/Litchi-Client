"""Regression: actual production renderer, disposable synthetic IPC, no live network or payment."""
from pathlib import Path
from functools import partial
from http.server import ThreadingHTTPServer
from threading import Thread
from playwright.sync_api import sync_playwright, expect
from visual_fixture import SCRIPT, QuietHandler, browser_path

ROOT=Path(__file__).resolve().parents[1]
PATCH=r"""
(() => {
 const q=window.__batch={failOrders:false,failInvite:false,failDetail:false,hideShop:false,walletOnly:false,price:1500,createCalls:0,transferCalls:0,copied:[]};
 const previous=window.__TAURI_INTERNALS__.invoke;
 window.__TAURI_INTERNALS__.invoke=async(command,args={})=>{
    if(command==="restore_session" && q.walletOnly){const v=await previous(command,args);return {...v,features:{...v.features,shop:false,orders:false,wallet:true}};}
    if(q.walletOnly && command==="payment_methods")return [{id:7,name:"QA Pay",handling_fee_fixed:0,handling_fee_percent:0}];
    if(q.walletOnly && command==="create_topup"){q.topupCreated=true;return "QA-TOPUP";}
    if(q.walletOnly && command==="orders"){if(q.failOrders)throw Error("QA order transport down");const old=(await previous(command,args))[0];return q.topupCreated?[{...old,trade_no:"QA-TOPUP",period:"topup",status:q.topupPaid?3:0,paid_at:q.topupPaid?old.created_at:null},old]:[old];}
    if(q.walletOnly && command==="order_detail" && args.tradeNo==="QA-TOPUP")return {...await previous(command,args),period:"topup",status:q.topupPaid?3:0,paid_at:null};
    if(command==="restore_session" && q.hideShop){const v=await previous(command,args);return {...v,features:{...v.features,shop:false,gift_card:true}};}
    if(command==="orders" && q.failOrders)throw Error("QA order transport down");
    if(command==="catalog"){const v=await previous(command,args);return {...v,plans:v.plans.map(p=>({...p,month_price:q.price}))};}
    if(command==="order_detail" && q.failDetail)throw Error("QA order detail unavailable");
    if(command==="invite_info"){
      if(q.failInvite)throw Error("QA invite transport down");
      return {codes:[{code:"QA-ONE",pv:0,created_at:1800000000},{code:"QA-TWO",pv:0,created_at:1800000000}],stat:[2,1000,0,10,1000]};
    }
    if(command==="transfer_commission"){q.transferCalls++;return;}
    if(command==="create_order"){q.createCalls++;throw Error("套餐价格或周期已变更，请刷新核对");}
    return previous(command,args);
 };
 Object.defineProperty(navigator,"clipboard",{value:{writeText:async(v)=>q.copied.push(v)},configurable:true});
})();
"""

def main():
    server=ThreadingHTTPServer(("127.0.0.1",0),partial(QuietHandler,directory=ROOT/"dist"))
    Thread(target=server.serve_forever,daemon=True).start()
    url=f"http://127.0.0.1:{server.server_port}"
    try:
        with sync_playwright() as p:
            browser=p.chromium.launch(executable_path=browser_path(),headless=True)
            def fresh(hide_shop=False,wallet_only=False):
                page=browser.new_page(viewport={"width":960,"height":680},locale="zh-CN")
                page.add_init_script(SCRIPT+PATCH+("window.__batch.hideShop=true;" if hide_shop else "")+("window.__batch.walletOnly=true;" if wallet_only else ""))
                page.route("**/*",lambda r:r.continue_() if r.request.url.startswith(url+"/") else r.abort())
                page.goto(url,wait_until="networkidle")
                return page
            # A second invitation's copy action overwrites the first-code
            # preview; then the list-level copy button copies a different link.
            page=fresh()
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="邀请好友",exact=True).click()
            field=page.get_by_role("textbox",name="邀请链接")
            expect(field).to_have_value("https://example.invalid/register?code=QA-ONE")
            page.locator(".catalog-item").filter(has_text="QA-TWO").get_by_role("button",name="复制邀请链接",exact=True).click()
            expect(field).to_have_value("https://example.invalid/register?code=QA-ONE")
            page.get_by_role("button",name="复制链接",exact=True).click()
            expect(page.get_by_text("已复制",exact=True)).to_be_visible()
            assert page.evaluate("window.__batch.copied")==["https://example.invalid/register?code=QA-TWO","https://example.invalid/register?code=QA-ONE"]
            print("B1 PASS",flush=True)
            page.close()
            # Independent gift flag must expose an entry regardless of the shop flag.
            page=fresh(hide_shop=True)
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="礼品卡兑换",exact=True).click()
            g=page.get_by_role("dialog",name="礼品卡兑换"); expect(g).to_be_visible()
            g.get_by_role("button",name="关闭",exact=True).click()
            expect(page.get_by_role("button",name="礼品卡兑换",exact=True)).to_be_visible()
            print("B2 PASS",flush=True)
            page.close()

            # A failed read retains prior commission snapshot, but the action
            # should be gated until the user can re-read actual available funds.
            page=fresh()
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="划转",exact=True).click()
            d=page.get_by_role("dialog",name="划转到余额")
            expect(d.get_by_text("10.00",exact=False)).to_be_visible()
            d.get_by_role("button",name="关闭",exact=True).click()
            page.evaluate("window.__batch.failInvite=true")
            page.get_by_role("button",name="划转",exact=True).click()
            d=page.get_by_role("dialog",name="划转到余额")
            expect(d.get_by_text("QA invite transport down",exact=False)).to_be_visible()
            d.get_by_role("textbox").fill("5")
            expect(d.get_by_role("button",name="划转到余额",exact=True)).to_be_disabled()
            page.evaluate("window.__batch.failInvite=false")
            d.get_by_role("button",name="重试",exact=True).click()
            expect(d.get_by_role("button",name="划转到余额",exact=True)).to_be_enabled()
            assert page.evaluate("window.__batch.transferCalls")==0
            print("B3 PASS",flush=True)
            page.close()

            # Purchase rejects stale price on native revalidation, but the
            # same modal retains the obsolete plan and allows retry unchanged.
            page=fresh()
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="套餐",exact=True).click()
            page.get_by_role("button",name="选择套餐",exact=True).click()
            purchase=page.get_by_role("dialog",name="购买套餐")
            expect(purchase).to_be_visible()
            page.evaluate("window.__batch.price=2000")
            purchase.get_by_role("button",name="确认创建订单",exact=True).click()
            expect(purchase.get_by_text("套餐价格或周期已变更，请刷新核对",exact=False)).to_be_visible()
            expect(purchase.locator(".purchase-total")).to_contain_text("20.00")
            expect(purchase.get_by_role("button",name="确认创建订单",exact=True)).to_be_enabled()
            assert page.evaluate("window.__batch.createCalls")==1
            print("B4 PASS",flush=True)
            page.close()
            # Failure of the detail endpoint should offer a retry instead of
            # leaving order dialog absent and error unrelated to the selected row.
            page=fresh()
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="订单记录",exact=True).click()
            expect(page.get_by_role("button",name="查看详情",exact=False)).to_be_visible()
            page.evaluate("window.__batch.failDetail=true")
            page.get_by_role("button",name="查看详情",exact=False).click()
            d=page.get_by_role("dialog",name="订单详情")
            expect(d.get_by_text("QA order detail unavailable",exact=False)).to_be_visible(timeout=15000)
            page.evaluate("window.__batch.failDetail=false")
            d.get_by_role("button",name="重试",exact=True).click()
            expect(d.get_by_text("QA order detail unavailable",exact=False)).not_to_be_visible()
            expect(d.get_by_text("QA-ORDER-001",exact=True)).to_be_visible()
            print("B5 PASS",flush=True)
            page.close()
            page=fresh(wallet_only=True)
            errors=[]
            page.on("pageerror",lambda e:errors.append(str(e)))
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="充值",exact=True).click()
            d=page.get_by_role("dialog",name="余额充值")
            d.get_by_role("button",name="¥10.00",exact=True).click()
            d.get_by_role("button",name="创建充值订单",exact=True).click(timeout=3000)
            expect(d).not_to_be_visible()
            expect(page.get_by_role("dialog",name="完成支付")).to_be_visible()
            print("B6 PASS",flush=True)
            # A toast may still be portalled into the just-closed recharge
            # dialog. Change theme while the order is closing, then repeat
            # modal close / navigation to exercise the same lifecycle.
            page.get_by_role("dialog",name="完成支付").get_by_role("button",name="关闭",exact=True).click()
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="设置",exact=True).click()
            for label,theme in [("深色","dark"),("浅色","light")]:
                page.locator(".quick-prefs").get_by_role("button",name="主题",exact=True).click()
                page.get_by_role("menuitemradio",name=label,exact=True).click()
                page.wait_for_function("document.documentElement.dataset.theme === "+repr(theme))
                expect(page.get_by_role("navigation",name="主导航")).to_be_visible()
            assert not errors, errors
            print("B7 PASS",flush=True)
            page.close()
            page=fresh(wallet_only=True)
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="订单记录",exact=True).click()
            expect(page.get_by_text("QA-ORDER-001",exact=True)).to_have_count(0)
            page.get_by_role("navigation",name="主导航").get_by_role("button",name="账户",exact=True).click()
            page.get_by_role("button",name="充值",exact=True).click()
            d=page.get_by_role("dialog",name="余额充值")
            d.get_by_role("button",name="¥10.00",exact=True).click()
            page.evaluate("""() => {const prev=window.__TAURI_INTERNALS__.invoke;window.__TAURI_INTERNALS__.invoke=async(c,a)=>{const v=await prev(c,a);if(c==="create_topup")window.__batch.failOrders=true;return v}}""")
            d.get_by_role("button",name="创建充值订单",exact=True).click()
            expect(d).not_to_be_visible()
            d=page.get_by_role("dialog",name="完成支付")
            expect(d.get_by_text("读取商城失败：",exact=False)).to_be_visible()
            expect(d).to_be_visible()
            d.get_by_role("button",name="QA Pay",exact=True).click()
            expect(d.get_by_role("button",name="继续支付",exact=True)).to_be_disabled()
            page.evaluate("window.__batch.failOrders=false")
            d.get_by_role("button",name="重试",exact=True).click()
            expect(d.get_by_role("button",name="继续支付",exact=True)).to_be_enabled()
            assert d.get_by_text("QA-TOPUP",exact=True).is_visible()
            assert page.get_by_text("QA-ORDER-001",exact=True).count()==0
            print("B9 PASS",flush=True)
            page.close()
            browser.close()
    finally:
        server.shutdown()
        server.server_close()
if __name__=="__main__":
    main()
