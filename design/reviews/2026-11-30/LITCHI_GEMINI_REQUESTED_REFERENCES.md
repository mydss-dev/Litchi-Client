# Litchi / Gemini requested visual implementation references

These are current local working-tree visual sources. Historical HTML is a visual baseline; new design departures must be named, not silently assumed approved. No app implementation has been changed in this discussion. The separate app_icon.png is the actual current generated brand asset.


## design/approved/2026-11-25/account.html

```html
<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
<meta name="theme-color" content="#fffefd" />
<title>Litchi · 我的账户｜Elegant 账户页 · V3 稳定修正版</title>
<style>
:root{
 --stage:#eaeef0;--paper:#fcfdfc;--surface:#fff;--text:#171c1c;--muted:#84908c;--line:#e7edeb;
 --mint:#b6efe1;--mint-strong:#70ddbf;--mint-deep:#1b7665;--soft:#f3f7f6;--shadow:0 18px 52px rgba(35,61,55,.055);
 --accent:#ee685b;--nav:rgba(250,252,251,.88);
 color-scheme:light;
}
*{box-sizing:border-box} html,body{margin:0;min-height:100%;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Display","PingFang SC","Microsoft Yahei",Inter,Arial,sans-serif;-webkit-font-smoothing:antialiased}body{background:var(--stage);color:var(--text)}button{font:inherit;cursor:pointer}button:focus-visible{outline:3px solid var(--mint-deep);outline-offset:3px}svg{display:block;flex-shrink:0}button,input{touch-action:manipulation}
.app-layout{min-height:100vh;display:flex;justify-content:center;align-items:center;gap:56px;padding:38px 28px}.side{width:310px;align-self:center}.side .eyebrow{letter-spacing:.18em;font-size:11px;font-weight:800;color:#4f8176}.side h1{font-size:32px;line-height:1.25;letter-spacing:-1px;margin:16px 0 14px}.side p{font-size:14px;line-height:1.9;color:#687571;margin:0 0 22px}.buttons{display:flex;gap:8px;margin:20px 0 26px}.switch{border:1px solid #dbe5e0;background:white;border-radius:14px;padding:11px 16px;font-size:13px;font-weight:700;color:#404d48}.switch.active{background:#202a26;color:white;border-color:#202a26}.spec{display:flex;gap:14px;align-items:center;padding:13px 0;border-top:1px solid #d5dedb;font-size:13px;color:#64706b}.spec strong{margin-left:auto;color:#222f2a;font-weight:700}.swatch{width:25px;height:25px;border:1px solid rgba(0,0,0,.07);border-radius:9px}.side small{font-size:12px;line-height:1.8;color:#84908a;display:block;margin-top:25px}
.device{width:396px;height:854px;position:relative;flex-shrink:0;padding:7px;border-radius:51px;background:#161b1a;border:1px solid #35423e;box-shadow:0 28px 90px rgba(18,39,31,.19),inset 0 0 0 2px #38433f}.screen{height:100%;border-radius:44px;position:relative;overflow:hidden;background:var(--paper)}.status{height:39px;display:flex;align-items:flex-end;justify-content:space-between;padding:0 27px 6px 28px;font-size:13px;font-weight:750;letter-spacing:-.3px;position:relative;z-index:5}.camera{width:18px;height:18px;background:#0d1415;border:3px solid #232b29;position:absolute;left:calc(50% - 9px);top:10px;border-radius:50%;box-shadow:inset 0 0 0 2px #080d0d}.status-right{display:flex;align-items:center;gap:5px}.battery{height:11px;width:22px;border:1.6px solid currentColor;border-radius:3px;position:relative;padding:1px}.battery:after{content:"";position:absolute;width:2px;height:5px;right:-4px;top:2px;background:currentColor;border-radius:1px}.battery i{display:block;width:82%;height:100%;background:currentColor;border-radius:1px}
.scroller{height:calc(100% - 39px);overflow-y:auto;overscroll-behavior:contain;scrollbar-width:none;padding:14px 20px 124px}.scroller::-webkit-scrollbar{display:none}.header{display:flex;align-items:center;justify-content:space-between;padding:7px 0 20px}.header h2{font-size:31px;letter-spacing:-1.3px;line-height:1.1;margin:0;font-weight:800}.header p{margin:7px 0 0;font-size:12px;color:var(--muted)}.round-btn{width:39px;height:39px;border-radius:50%;display:grid;place-items:center;border:1px solid var(--line);background:var(--surface);color:#61716c;box-shadow:0 4px 16px rgba(28,45,36,.025)}
.identity{display:flex;align-items:center;gap:12px;padding:6px 0 27px}.avatar{height:49px;width:49px;border-radius:17px;background:#222c29;color:#fff;display:grid;place-items:center;font-size:19px;font-weight:800;letter-spacing:-1px;position:relative}.avatar:after{content:"";width:9px;height:9px;border-radius:50%;background:#f18470;position:absolute;right:-1px;bottom:0;border:2px solid var(--paper)}.identity-main{min-width:0;flex:1}.identity-name{font-size:15px;font-weight:750;letter-spacing:.2px}.identity-email{color:var(--muted);font-size:11px;margin-top:4px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.manage{display:flex;align-items:center;gap:3px;border:0;background:transparent;color:#56625e;font-size:11px;font-weight:700;padding:8px 0}
.plan{border-radius:27px;background:linear-gradient(128deg,#c8f5ea 0%,#b1edde 55%,#a5e9d6 100%);min-height:228px;padding:22px 22px 21px;position:relative;overflow:hidden;box-shadow:0 14px 30px rgba(54,154,123,.12)}.plan:before{content:"";position:absolute;width:200px;height:200px;right:-66px;top:-91px;border:1px solid rgba(255,255,255,.55);border-radius:50%;box-shadow:0 0 0 28px rgba(255,255,255,.095),0 0 0 58px rgba(255,255,255,.065)}.plan:after{content:"";position:absolute;right:12px;bottom:-104px;width:210px;height:210px;border:1px solid rgba(255,255,255,.38);border-radius:50%}.plan-top,.plan-bottom{display:flex;align-items:center;justify-content:space-between;gap:12px;position:relative;z-index:1}.plan-caption{display:flex;align-items:center;gap:7px;font-size:12px;font-weight:700;color:#2a6458}.crown-icon{width:26px;height:26px;background:rgba(255,255,255,.42);border-radius:9px;display:grid;place-items:center}.renew{background:#182320;color:white;padding:9px 14px;border:0;border-radius:25px;font-size:11px;font-weight:750;display:flex;align-items:center;gap:6px;box-shadow:0 7px 14px rgba(18,43,33,.12)}.plan-title{font-size:28px;letter-spacing:-.8px;font-weight:820;margin:24px 0 5px;position:relative;z-index:1;line-height:1.25}.plan-sub{font-size:11px;color:#426a5e;position:relative;z-index:1}.plan-line{height:1px;background:rgba(40,116,92,.17);margin:21px 0 16px;position:relative;z-index:1}.plan-meta{position:relative;z-index:1;display:grid;grid-template-columns:1fr 1fr;gap:20px}.plan-meta span{display:block;color:#4a7c6e;font-size:11px;margin-bottom:6px}.plan-meta strong{font-size:14px;font-weight:750;letter-spacing:-.15px}.plan-meta .right{border-left:1px solid rgba(40,116,92,.2);padding-left:18px}
.section-title{display:flex;align-items:center;justify-content:space-between;margin:35px 1px 16px}.section-title h3{margin:0;font-size:17px;font-weight:780;letter-spacing:-.5px}.section-title p{margin:0;font-size:11px;color:var(--muted)}.services{border-radius:24px;background:var(--surface);border:1px solid var(--line);overflow:hidden;box-shadow:0 9px 28px rgba(36,59,50,.025)}.service{width:100%;display:flex;align-items:center;text-align:left;gap:12px;border:0;background:transparent;padding:12px 16px;min-height:61px;color:var(--text);position:relative}.service:not(:last-child):after{position:absolute;content:"";left:61px;right:16px;bottom:0;height:1px;background:#eef1f0}.service:active{background:#f7fbfa}.service-icon{width:34px;height:34px;border-radius:12px;background:#f3f6f5;display:grid;place-items:center;color:#677873}.service:nth-child(1) .service-icon,.service:nth-child(4) .service-icon{background:#edf8f4;color:#2b9c7c}.service:nth-child(6) .service-icon{background:#f5f5f8;color:#6b7280}.service-label{flex:1;font-size:13px;font-weight:640}.chev{color:#a0aba7}.footer-note{font-size:10px;color:#a3aeaa;text-align:center;margin-top:22px}
.nav-overlay{position:absolute;left:13px;right:13px;bottom:23px;z-index:10;padding:5px;background:var(--nav);backdrop-filter:blur(22px) saturate(1.25);-webkit-backdrop-filter:blur(22px) saturate(1.25);border:1px solid rgba(224,233,229,.9);border-radius:34px;display:grid;grid-template-columns:repeat(4,1fr);box-shadow:0 9px 28px rgba(34,50,43,.11),0 1px 5px rgba(34,50,43,.035)}.nav-btn{border:0;border-radius:29px;background:transparent;min-width:0;min-height:54px;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:4px;color:#687672;font-size:10px;font-weight:600;transition:all .22s ease}.nav-btn.active{color:#b03a26;background:rgba(242,94,72,.16);box-shadow:none}.nav-btn svg{width:20px;height:20px}.homebar{position:absolute;width:110px;height:4px;border-radius:10px;background:#313a36;bottom:9px;left:calc(50% - 55px);z-index:11}.toast{position:absolute;z-index:25;top:57px;left:45px;right:45px;text-align:center;background:rgba(24,38,32,.93);color:#fff;padding:12px 13px;border-radius:14px;box-shadow:0 7px 18px rgba(0,0,0,.16);font-size:12px;opacity:0;transform:translateY(-9px);pointer-events:none;transition:.2s}.toast.show{opacity:1;transform:translateY(0)}
.detail{position:absolute;inset:39px 0 0;background:var(--paper);z-index:8;padding:20px;display:none}.detail.show{display:block}.detail-back{border:0;background:none;color:var(--text);display:flex;align-items:center;gap:7px;font-size:14px;font-weight:700;padding:6px 0 24px}.detail h2{font-size:28px;margin:3px 0 12px}.detail p{color:var(--muted);line-height:1.7;font-size:13px}
body.dark{--stage:#151a19;--paper:#111816;--surface:#1d2723;--text:#eaf3ef;--muted:#a2b5ad;--line:#2b3933;--soft:#222f2a;--nav:rgba(33,43,39,.88);color-scheme:dark}.dark .device{border-color:#43524b}.dark .avatar{background:#e2f0e9;color:#16241f}.dark .service-icon{background:#2a3932;color:#a1b8af}.dark .service:nth-child(1) .service-icon,.dark .service:nth-child(4) .service-icon{background:#214638;color:#84d3b5}.dark .service:nth-child(6) .service-icon{background:#333a3f;color:#aab7b6}.dark .service:after{background:#2a3933}.dark .service:active{background:#25352d}.dark .round-btn{color:#aabdb5}.dark .manage{color:#a8bdb4}.dark .nav-btn.active{background:rgba(255,138,114,.17);color:#ff8a72}.dark .homebar{background:#d4e0da}.dark .side h1{color:#e9f4ed}.dark .side p,.dark .side small{color:#a6b9af}.dark .spec{border-color:#36423c;color:#a6b9af}.dark .spec strong{color:#eaf4ef}.dark .switch{border-color:#3d4b44;background:#202c25;color:#e3eee8}.dark .switch.active{background:#b6efe1;color:#192923;border-color:#b6efe1}
@media (max-width:840px){.app-layout{gap:0;padding:0;display:block;background:var(--paper)}.side{display:none}.device{width:100%;height:100dvh;min-height:600px;padding:0;border:0;box-shadow:none;border-radius:0}.screen{border-radius:0}.nav-overlay{bottom:max(23px,env(safe-area-inset-bottom))}.homebar{bottom:10px}}@media (min-width:841px) and (max-height:920px){.app-layout{padding:14px 24px}.device{transform:scale(.93)}}

/* V2 refinement: calm monochrome services; structured account + mint subscription */
.scroller{padding-top:14px}
.header{padding-bottom:16px}
.identity{
  min-height:103px;padding:16px 14px;margin:0 0 19px;gap:13px;
  background:linear-gradient(112deg,#f1f6f4 0%,#fafcfb 72%,#f8faf9 100%);
  border:1px solid #e5ece8;border-radius:23px;
  box-shadow:0 5px 18px rgba(32,65,51,.025)
}
.avatar{height:51px;width:51px;border-radius:17px;background:#263933;color:#fff;box-shadow:0 3px 9px rgba(24,51,40,.08)}
.avatar:after{width:10px;height:10px;background:#64c79d;border:2px solid #f6faf8}
.identity-kicker{font-size:10px;font-weight:700;color:#75837c;display:flex;gap:5px;align-items:center;margin-bottom:4px}
.status-dot{height:6px;width:6px;border-radius:50%;background:#4faf88;display:inline-block}
.identity-name{font-size:17px;letter-spacing:.1px;font-weight:800}
.identity-email{font-size:11px;color:#8a9890;margin-top:4px}
.manage{color:#445d51;font-size:10px;font-weight:750;gap:2px;white-space:nowrap;padding:9px 9px;border:1px solid #dce8e2;border-radius:16px;background:#fff;box-shadow:0 2px 4px rgba(30,60,44,.02)}
.plan{min-height:232px;padding:20px 19px 21px;background:linear-gradient(119deg,#d5f6ec 0%,#c2f0e3 55%,#b8e9da 100%);box-shadow:0 11px 27px rgba(63,153,124,.075);border:1px solid rgba(64,135,107,.08)}
.plan:before{top:-107px;right:-62px;width:230px;height:230px;box-shadow:0 0 0 28px rgba(255,255,255,.085),0 0 0 57px rgba(255,255,255,.055)}
.plan:after{right:-138px;bottom:-170px;width:310px;height:310px;opacity:.3}
.plan-caption{font-size:11px;color:#3c7865;font-weight:730;letter-spacing:.1px}
.crown-icon{background:rgba(255,255,255,.54);width:27px;height:27px;border-radius:10px}
.plan-state{display:flex;align-items:center;gap:5px;background:rgba(255,255,255,.47);border:1px solid rgba(255,255,255,.5);color:#2c765e;font-size:10px;font-weight:800;padding:7px 10px;border-radius:20px;z-index:2}
.plan-state-dot{width:6px;height:6px;border-radius:50%;background:#329a73}
.plan-content{position:relative;z-index:2;margin-top:27px}
.plan-overline{font-size:9px;font-weight:800;letter-spacing:1.7px;color:#4d907b;margin-bottom:5px}
.plan-title{font-size:27px;letter-spacing:-.9px;margin:0 0 7px;color:#19372b}
.plan-sub{font-size:11px;color:#518675}
.plan-demo{color:#6ca48e;font-size:10px}
.plan-line{margin:20px 0 14px;background:rgba(32,104,78,.15)}
.plan-bottom{align-items:center;gap:12px}
.plan-meta{min-width:0;flex:1;gap:10px;grid-template-columns:1fr 1fr}
.plan-meta span{font-size:10px;margin-bottom:5px;color:#5a8e7c}
.plan-meta strong{font-size:12px;color:#1e4b3a;white-space:nowrap}
.plan-meta .right{border-left:1px solid rgba(36,103,80,.17);padding-left:11px}
.renew{padding:9px 12px;border-radius:15px;background:#1e3029;color:#fff;font-size:11px;white-space:nowrap;box-shadow:0 5px 10px rgba(16,43,33,.09)}
.section-title{margin-top:29px;margin-bottom:13px}
.section-title h3{font-size:16px}
.section-title p{color:#9ba5a0;font-size:10px}
.services{border-radius:23px;border-color:#e9eeec;box-shadow:none}
.service{min-height:57px;padding:10px 15px;gap:12px}
.service:not(:last-child):after{left:61px;right:15px;background:#edf0ee;height:1px}
.service-icon,.service:nth-child(1) .service-icon,.service:nth-child(4) .service-icon,.service:nth-child(6) .service-icon{
  width:33px;height:33px;border-radius:11px;background:#f3f5f4;color:#687772;
}
.service-icon svg{width:18px;height:18px}
.service-label{font-weight:630;font-size:13px}
.chev{color:#a8b1ad}
.footer-note{display:none}
.dark .identity{background:linear-gradient(112deg,#26362e,#1a2621);border-color:#31463b;box-shadow:none}
.dark .avatar{background:#d5ebe0;color:#1b3024}
.dark .avatar:after{border-color:#26362e}
.dark .identity-kicker{color:#a2b8ac}
.dark .identity-email{color:#96a99c}
.dark .manage{background:#2a3b31;border-color:#395345;color:#d2e5d9}
.dark .service-icon,.dark .service:nth-child(1) .service-icon,.dark .service:nth-child(4) .service-icon,.dark .service:nth-child(6) .service-icon{background:#27342d;color:#b3c3b9}
.dark .plan{border-color:#568c77}
@media(max-width:560px){.identity{padding-left:13px;padding-right:13px}.plan{padding-left:18px;padding-right:18px}.plan-meta strong{font-size:12px}}

/* V3: neutral + coral palette, coordinated with the existing coral nav. */
:root{
 --stage:#f1f1f3;--paper:#fffefd;--surface:#ffffff;--text:#202226;
 --muted:#83858c;--line:#ebebee;--soft:#faf9f8;
 --nav:rgba(252,252,252,.9);--accent:#ee685b;
}
body{color:var(--text)}
body:not(.dark) .device{background:#202124;border-color:#32333a;box-shadow:0 30px 85px rgba(35,34,46,.17)}
body:not(.dark) .header p{color:#96959a}
body:not(.dark) .round-btn{color:#7c8087;border-color:#ececf0}
/* Header account card is mostly neutral; a softly colored identity tile anchors it. */
body:not(.dark) .identity{
 background:linear-gradient(115deg,#ffffff 5%,#fcfbfb 68%,#fff8f6 100%);
 border:1px solid #ecebef;box-shadow:0 5px 17px rgba(41,42,52,.025);
}
body:not(.dark) .avatar{background:#fce3dc;color:#ba4635;box-shadow:none}
body:not(.dark) .avatar:after{background:#43b884;border-color:#fff9f6}
body:not(.dark) .identity-kicker{color:#929399}
body:not(.dark) .identity-name{color:#24252a}
body:not(.dark) .identity-email{color:#92929a}
body:not(.dark) .manage{color:#7b6160;background:#fff;border-color:#f0e7e7;box-shadow:none}
/* The single tinted hero is delicate peach, not a saturated block. */
body:not(.dark) .plan{
 background:linear-gradient(123deg,#fff5f1 0%,#ffede8 57%,#ffe5e0 100%);
 border:1px solid #f7dad4;
 box-shadow:0 11px 28px rgba(184,96,83,.07);
}
body:not(.dark) .plan:before{border-color:rgba(255,255,255,.82);box-shadow:0 0 0 28px rgba(255,255,255,.16),0 0 0 56px rgba(255,255,255,.1)}
body:not(.dark) .plan:after{border-color:rgba(255,255,255,.62)}
body:not(.dark) .plan-caption{color:#a45a4f}
body:not(.dark) .crown-icon{color:#c55d4b;background:rgba(255,255,255,.69)}
body:not(.dark) .plan-state{background:rgba(255,255,255,.68);border-color:rgba(255,255,255,.87);color:#597261}
body:not(.dark) .plan-state-dot{background:#3bac77}
body:not(.dark) .plan-overline{color:#b5746b}
body:not(.dark) .plan-title{color:#25262a}
body:not(.dark) .plan-sub{color:#87716f}
body:not(.dark) .plan-demo{color:#b5a09d}
body:not(.dark) .plan-line{background:rgba(154,109,103,.19)}
body:not(.dark) .plan-meta span{color:#9e7d78}
body:not(.dark) .plan-meta strong{color:#302c2d}
body:not(.dark) .plan-meta .right{border-left-color:rgba(154,109,103,.19)}
body:not(.dark) .renew{background:#282629;box-shadow:0 5px 12px rgba(35,30,34,.1)}
/* Service rows should be monochrome: avoid six colored icons. */
body:not(.dark) .services{border-color:#ebebee;background:#fff}
body:not(.dark) .service-icon,
body:not(.dark) .service:nth-child(1) .service-icon,
body:not(.dark) .service:nth-child(4) .service-icon,
body:not(.dark) .service:nth-child(6) .service-icon{
 background:#f4f4f5;color:#737780;
}
body:not(.dark) .service:not(:last-child):after{background:#efeff1}
body:not(.dark) .service:active{background:#fff7f5}
body:not(.dark) .chev{color:#b8b9bf}
body:not(.dark) .nav-overlay{border-color:rgba(229,228,232,.95);box-shadow:0 8px 23px rgba(36,34,40,.095)}
body:not(.dark) .nav-btn{color:#777c83}
body:not(.dark) .nav-btn.active{background:#fce7e2;color:#c64e40}
body:not(.dark) .homebar{background:#36363b}
body:not(.dark) .side .eyebrow{color:#b36c5f}
body:not(.dark) .side h1{color:#29282d}
body:not(.dark) .side p{color:#807d81}
body:not(.dark) .switch.active{background:#29282d;border-color:#29282d}
/* Dark mode: graphite and muted coral, no green surface cast. */
body.dark{
 --stage:#111216;--paper:#141519;--surface:#202126;--text:#f4f2f2;
 --muted:#a4a0a5;--line:#303137;--soft:#212026;
 --nav:rgba(34,35,40,.88)
}
.dark .device{background:#0e0f13;border-color:#3a3940}
.dark .identity{background:linear-gradient(115deg,#24242a 0%,#2a2528 100%);border:1px solid #3a3337;box-shadow:none}
.dark .avatar{background:#4b3436;color:#ffd5c9;box-shadow:none}
.dark .avatar:after{background:#4cb991;border-color:#332a2d}
.dark .identity-kicker,.dark .identity-email{color:#aaa3a6}
.dark .identity-name{color:#f7f4f4}
.dark .manage{background:#322c30;color:#f3c1b8;border:1px solid #4a3d3f}
.dark .plan{background:linear-gradient(124deg,#453338 0%,#3b3036 57%,#343038 100%);border:1px solid #68494c;box-shadow:0 11px 28px rgba(0,0,0,.13)}
.dark .plan-caption{color:#ffd1c7}
.dark .crown-icon{background:#684950;color:#ffdcd5}
.dark .plan-state{background:#59484d;border:1px solid #6d5458;color:#dfece5}
.dark .plan-state-dot{background:#5ad19a}
.dark .plan-overline{color:#e2b0ac}
.dark .plan-title{color:#fff7f5}
.dark .plan-sub{color:#e1c8c7}
.dark .plan-demo{color:#c7a8a7}
.dark .plan-line{background:rgba(255,210,205,.19)}
.dark .plan-meta span{color:#ceb1af}
.dark .plan-meta strong{color:#fff3f0}
.dark .plan-meta .right{border-left-color:rgba(255,210,205,.19)}
.dark .renew{background:#f3e4e1;color:#2d2529;box-shadow:none}
.dark .services{border-color:#333439;background:#202126}
.dark .service-icon,.dark .service:nth-child(1) .service-icon,.dark .service:nth-child(4) .service-icon,.dark .service:nth-child(6) .service-icon{background:#313238;color:#aeb1b8}
.dark .service:not(:last-child):after{background:#33343a}
.dark .service:active{background:#2a292e}
.dark .chev{color:#777a83}
.dark .round-btn{color:#b7b7be;background:#212126;border-color:#37373e}
.dark .nav-overlay{border-color:#414048;box-shadow:0 8px 24px rgba(0,0,0,.35)}
.dark .nav-btn.active{background:rgba(242,94,72,.20);color:#ff9888}
.dark .homebar{background:#d5d3d7}
.dark .side h1{color:#f5f2f2}
.dark .side p,.dark .side small{color:#afaaad}
.dark .spec{border-color:#373339;color:#aaa5a9}
.dark .spec strong{color:#f5eeee}
.dark .switch{background:#28262c;border-color:#413b41;color:#f6ecec}
.dark .switch.active{background:#f5d6ce;border-color:#f5d6ce;color:#3a282b}

/* Stable V3 correction: define text colors explicitly on interactive elements,
   rather than relying on native button colors or inherited text. */
body:not(.dark) .identity-name,
body:not(.dark) .service-label,
body:not(.dark) .service,
body:not(.dark) .section-title h3{color:#24252a !important;opacity:1}
body:not(.dark) .renew,
body:not(.dark) .renew svg{color:#ffffff !important;opacity:1}
body:not(.dark) .manage{color:#7b6160 !important}
body:not(.dark) .plan-title{color:#25262a !important}
body.dark .service-label,
body.dark .service,
body.dark .section-title h3{color:#f4f2f2 !important;opacity:1}
body.dark .renew,
body.dark .renew svg{color:#2d2529 !important;opacity:1}
/* Accessibility and small tactile refinements only; preserve V3 geometry. */
button{appearance:none;-webkit-appearance:none;-webkit-tap-highlight-color:transparent}
button:focus-visible{outline:2px solid #c64e40;outline-offset:2px}
.service{transition:background-color 150ms ease}
.renew,.manage{transition:transform 150ms ease}
.renew:active,.manage:active{transform:scale(.98)}
@media(prefers-reduced-motion:reduce){.service,.renew,.manage{transition:none}}
</style>
</head>
<body>
<!-- Inline icon set avoids external CDN dependencies: file works offline. -->
<svg aria-hidden="true" width="0" height="0" style="position:absolute;overflow:hidden">
<symbol id="i-refresh" viewBox="0 0 24 24"><path d="M20 7v5h-5M4 17v-5h5M5.5 9A7.6 7.6 0 0 1 19 7l1 5M4 12l1 5a7.6 7.6 0 0 0 13.5-2"/></symbol>
<symbol id="i-arrow" viewBox="0 0 24 24"><path d="m5 12 14 0m-6-6 6 6-6 6"/></symbol>
<symbol id="i-chev" viewBox="0 0 24 24"><path d="m9 5 7 7-7 7"/></symbol>
<symbol id="i-crown" viewBox="0 0 24 24"><path d="M2.5 7.5 7 11l5-7 5 7 4.5-3.5-2.2 11h-14zM5.5 21h13"/></symbol>
<symbol id="i-wallet" viewBox="0 0 24 24"><rect x="3" y="6" width="18" height="15" rx="3"/><path d="M3 10h18M5 6V4a2 2 0 0 1 2-2h11"/><path d="M15 15h4"/></symbol>
<symbol id="i-receipt" viewBox="0 0 24 24"><path d="M5 3h14v18l-3-2-4 2-4-2-3 2zM9 8h6m-6 4h6"/></symbol>
<symbol id="i-pulse" viewBox="0 0 24 24"><path d="M2 12h4l3-7 5 14 3-7h5"/></symbol>
<symbol id="i-chat" viewBox="0 0 24 24"><path d="M20 11.5a8.5 8.5 0 0 1-8.5 8.5 9 9 0 0 1-4-.9L3 21l1.3-4.5A8.5 8.5 0 1 1 20 11.5Z"/></symbol>
<symbol id="i-people" viewBox="0 0 24 24"><circle cx="9" cy="8" r="3"/><path d="M2.5 20v-2a6.5 6.5 0 0 1 13 0v2M17 5a3 3 0 0 1 0 6M17 14.5c2.8.3 4.5 2 4.5 5.5"/></symbol>
<symbol id="i-settings" viewBox="0 0 24 24"><path d="M10 2h4l.6 2.6 2.1 1.2L19.2 5l2 3.5-1.9 1.8v3l1.9 1.8-2 3.5-2.5-.8-2.1 1.2L14 22h-4l-.6-2.6-2.1-1.2-2.5.8-2-3.5 1.9-1.8v-3L2.8 8.5l2-3.5 2.5.8 2.1-1.2z"/><circle cx="12" cy="12" r="3"/></symbol>
<symbol id="i-home" viewBox="0 0 24 24"><path d="m3 10 9-7 9 7v11h-7v-7h-4v7H3z"/></symbol>
<symbol id="i-server" viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="8" rx="2"/><rect x="3" y="13" width="18" height="8" rx="2"/><path d="M7 7h.01M7 17h.01M11 7h7M11 17h7"/></symbol>
<symbol id="i-user" viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/></symbol>
<symbol id="i-back" viewBox="0 0 24 24"><path d="m15 18-6-6 6-6"/></symbol>
</svg>
<div class="app-layout">
 <aside class="side">
  <div class="eyebrow">LITCHI / DESIGN STUDY 03</div>
  <h1>账户页<br>Elegant 视觉原型</h1>
  <p>第三版：全局采用暖白、浅灰和荔枝珊瑚红。账户卡轻量化，套餐卡低饱和暖红，底部导航与整页保持同一色系。</p>
  <div class="buttons"><button class="switch active" id="btn-light">浅色模式</button><button class="switch" id="btn-dark">深色模式</button></div>
  <div class="spec"><span class="swatch" style="background:#fffefd"></span>页面底色<strong>#FFFEFD</strong></div>
  <div class="spec"><span class="swatch" style="background:#fff0ec"></span>暖珊瑚套餐卡<strong>#FFF0EC</strong></div>
  <div class="spec"><span class="swatch" style="background:#22252a"></span>黑色主文字 / 按钮<strong>#22252A</strong></div>
  <div class="spec"><span class="swatch" style="background:#f4f5f6"></span>浅灰服务图标底座<strong>#F4F5F6</strong></div>
  <small>仅演示布局和色彩。账号与套餐名称为模拟值；底部导航保留既定第三套的浅红选中态，Flutter 源码不改。</small>
 </aside>
 <div class="device" aria-label="Litchi 手机账户页预览">
  <main class="screen">
   <div class="camera" aria-hidden="true"></div>
   <div class="status" aria-hidden="true"><span>9:41</span><div class="status-right"><svg width="17" height="13" viewBox="0 0 17 13"><path fill="currentColor" d="M0 11h3V8H0v3Zm4 0h3V6H4v5Zm4 0h3V4H8v7Zm4 0h4V1h-4v10Z"/></svg><svg width="17" height="13" viewBox="0 0 17 13"><path stroke="currentColor" fill="none" stroke-width="2" stroke-linecap="round" d="M1 4.5q7.5-7 15 0M4.5 8q4-4 8 0"/><circle cx="8.5" cy="11" r="1.5" fill="currentColor"/></svg><div class="battery"><i></i></div></div></div>
   <div class="scroller" id="scroller">
    <header class="header"><div><h2>我的</h2><p>账户与订阅管理</p></div><button class="round-btn" aria-label="刷新" data-action="刷新账户信息"><svg width="18" height="18" stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"><use href="#i-refresh"/></svg></button></header>
    <section class="identity" aria-label="账户信息">
      <div class="avatar">L</div>
      <div class="identity-main">
        <div class="identity-kicker"><span class="status-dot"></span>已登录账户</div>
        <div class="identity-name">1910•••639</div>
        <div class="identity-email">account@example.com</div>
      </div>
      <button class="manage" data-page="管理账户">管理账户 <svg width="13" height="13" stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"><use href="#i-chev"/></svg></button>
    </section>
    <section class="plan" aria-label="当前套餐">
      <div class="plan-top">
        <div class="plan-caption"><span class="crown-icon"><svg width="17" height="17" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-crown"/></svg></span> 订阅计划</div>
        <div class="plan-state"><span class="plan-state-dot"></span>有效中</div>
      </div>
      <div class="plan-content">
        <div class="plan-overline">CURRENT PLAN</div>
        <div class="plan-title">高级套餐</div>
        <div class="plan-sub">你的服务正在有效期内 <span class="plan-demo">· 演示名称</span></div>
      </div>
      <div class="plan-line"></div>
      <div class="plan-bottom">
        <div class="plan-meta">
          <div><span>到期日期</span><strong>2043.10.31</strong></div>
          <div class="right"><span>剩余有效期</span><strong>6,183 天</strong></div>
        </div>
        <button class="renew" data-page="续费套餐">续费 <svg width="15" height="15" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round"><use href="#i-arrow"/></svg></button>
      </div>
    </section>
    <div class="section-title"><h3>账户服务</h3><p>6 项功能</p></div>
    <section class="services" aria-label="账户服务功能">
      <button class="service" data-page="我的钱包"><span class="service-icon"><svg width="19" height="19" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-wallet"/></svg></span><span class="service-label">我的钱包</span><svg class="chev" width="16" height="16" stroke="currentColor" stroke-width="1.8" fill="none"><use href="#i-chev"/></svg></button>
      <button class="service" data-page="订单记录"><span class="service-icon"><svg width="19" height="19" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-receipt"/></svg></span><span class="service-label">订单记录</span><svg class="chev" width="16" height="16" stroke="currentColor" stroke-width="1.8" fill="none"><use href="#i-chev"/></svg></button>
      <button class="service" data-page="流量用量"><span class="service-icon"><svg width="19" height="19" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-pulse"/></svg></span><span class="service-label">流量用量</span><svg class="chev" width="16" height="16" stroke="currentColor" stroke-width="1.8" fill="none"><use href="#i-chev"/></svg></button>
      <button class="service" data-page="工单支持"><span class="service-icon"><svg width="19" height="19" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-chat"/></svg></span><span class="service-label">工单支持</span><svg class="chev" width="16" height="16" stroke="currentColor" stroke-width="1.8" fill="none"><use href="#i-chev"/></svg></button>
      <button class="service" data-page="邀请好友"><span class="service-icon"><svg width="19" height="19" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-people"/></svg></span><span class="service-label">邀请好友</span><svg class="chev" width="16" height="16" stroke="currentColor" stroke-width="1.8" fill="none"><use href="#i-chev"/></svg></button>
      <button class="service" data-page="应用设置"><span class="service-icon"><svg width="19" height="19" stroke="currentColor" stroke-width="1.7" fill="none" stroke-linejoin="round"><use href="#i-settings"/></svg></span><span class="service-label">应用设置</span><svg class="chev" width="16" height="16" stroke="currentColor" stroke-width="1.8" fill="none"><use href="#i-chev"/></svg></button>
    </section><div class="footer-note">LITCHI · ELEGANT EXPERIENCE</div>
   </div>
   <section class="detail" id="detail" aria-live="polite"><button class="detail-back" id="back"><svg width="19" height="19" stroke="currentColor" stroke-width="2" fill="none"><use href="#i-back"/></svg>返回</button><h2 id="detail-title">账户服务</h2><p>这里是二级页面的结构演示。真实业务功能会保留原 Flutter 实现；目前只展示返回逻辑。</p></section>
   <nav class="nav-overlay" aria-label="底部导航">
     <button class="nav-btn" data-tab="连接"><svg stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"><use href="#i-home"/></svg>连接</button>
     <button class="nav-btn" data-tab="节点"><svg stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"><use href="#i-server"/></svg>节点</button>
     <button class="nav-btn" data-tab="套餐"><svg stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"><use href="#i-crown"/></svg>套餐</button>
     <button class="nav-btn active" data-tab="我的" aria-current="page"><svg stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"><use href="#i-user"/></svg>我的</button>
   </nav>
   <div class="homebar" aria-hidden="true"></div><div class="toast" id="toast" aria-live="polite"></div>
  </main>
 </div>
</div>
<script>
(function(){
 const body=document.body,light=document.getElementById('btn-light'),dark=document.getElementById('btn-dark'),detail=document.getElementById('detail'),detailTitle=document.getElementById('detail-title'),toast=document.getElementById('toast');let toastTimer;
 function showToast(str){toast.textContent=str;toast.classList.add('show');clearTimeout(toastTimer);toastTimer=setTimeout(()=>toast.classList.remove('show'),2150)}
 function setTheme(isDark){body.classList.toggle('dark',isDark);light?.classList.toggle('active',!isDark);dark?.classList.toggle('active',isDark)}
 light?.addEventListener('click',()=>setTheme(false));dark?.addEventListener('click',()=>setTheme(true));
 document.querySelectorAll('[data-page]').forEach(el=>el.addEventListener('click',()=>{detailTitle.textContent=el.dataset.page;detail.classList.add('show')}));
 document.getElementById('back').addEventListener('click',()=>detail.classList.remove('show'));
 document.querySelectorAll('[data-action]').forEach(el=>el.addEventListener('click',()=>showToast('HTML 原型：'+el.dataset.action)));
 document.querySelectorAll('[data-tab]').forEach(el=>el.addEventListener('click',()=>{if(el.dataset.tab!=='我的'){showToast('当前仅预览「我的」页，其他页面不在本次改版范围');return}detail.classList.remove('show')}));
 document.addEventListener('keydown',e=>{if(e.key==='Escape')detail.classList.remove('show')});
})();
</script>
</body>
</html>

```


## design/approved/2026-11-25/plans.html

```html
<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="theme-color" content="#fffefd">
<title>Litchi · 套餐订阅 · 推荐角标 V15</title>
<style>
:root {
  color-scheme:light;
  --paper:#fffefd; --ink:#242428; --sub:#82838b; --sub-strong:#65666e;
  --stroke:#e9e8eb; --stroke-strong:#dddde2; --surface:#ffffff; --muted-bg:#f7f7f8;
  --coral:#c75345; --coral-soft:#fce8e3; --peach-1:#fff7f3; --peach-2:#ffe8e2;
  --nav-bg:rgba(252,252,252,.92); --nav-active:#fae7e2;
  --shadow:0 10px 32px rgba(38,35,45,.045); --cta:#252429; --cta-ink:#ffffff;
}
*{box-sizing:border-box}
html,body{margin:0;min-height:100%;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Display","PingFang SC","Microsoft YaHei",Arial,sans-serif;-webkit-font-smoothing:antialiased}
body{background:#e9e8eb;color:var(--ink)}
button{font:inherit;cursor:pointer;-webkit-appearance:none;appearance:none;-webkit-tap-highlight-color:transparent}
button:focus-visible{outline:2px solid #c75345;outline-offset:2px}
svg{display:block;width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round;flex-shrink:0}
button:disabled{cursor:not-allowed;opacity:.5}
.workspace{min-height:100vh;display:flex;align-items:center;justify-content:center;gap:64px;padding:24px 28px}
.review{width:295px;flex:0 0 295px}
.review-eyebrow{font-size:11px;letter-spacing:.15em;text-transform:uppercase;font-weight:800;color:#ad655a}
.review h1{font-size:31px;line-height:1.22;letter-spacing:-1.1px;margin:14px 0 16px;color:#252429}
.review p{font-size:14px;line-height:1.85;color:#79767a;margin:0 0 20px}
.review h4{font-size:12px;margin:22px 0 10px;color:#46444a}
.review-controls{display:flex;gap:9px}
.review-controls button{padding:11px 15px;font-size:13px;font-weight:750;color:#55545a;background:#fff;border:1px solid #e0dfe2;border-radius:12px}
.review-controls button.active{background:#262429;border-color:#262429;color:white}
.spec{display:flex;align-items:center;border-top:1px solid #dddce0;padding:13px 0;gap:12px;font-size:12px;color:#76747b}
.spec strong{margin-left:auto;font-size:12px;color:#303036}
.spec-swatch{width:24px;height:24px;border-radius:8px;border:1px solid rgba(0,0,0,.05)}
.review-note{margin-top:18px;font-size:12px;line-height:1.8;color:#8d898e}
.device{width:396px;height:858px;position:relative;flex:0 0 396px;background:#232329;border-radius:49px;padding:7px;box-shadow:0 28px 92px rgba(31,29,41,.17),inset 0 0 0 2px #3d3e43}
.screen{height:100%;position:relative;overflow:hidden;background:var(--paper);border-radius:43px}
.statusbar{height:43px;padding:0 25px 7px;display:flex;align-items:end;justify-content:space-between;position:relative;font-size:13px;font-weight:750;letter-spacing:-.3px;z-index:3}
.camera{position:absolute;width:18px;height:18px;border-radius:50%;background:#080c0d;border:3px solid #283131;top:11px;left:calc(50% - 9px);box-shadow:inset 0 0 0 1px #0a1212}
.status-sigs{display:flex;align-items:center;gap:5px}
.battery{height:11px;width:22px;position:relative;border:1.5px solid currentColor;border-radius:3px;padding:1px}
.battery:after{content:"";height:5px;width:2px;position:absolute;right:-4px;top:2px;background:currentColor;border-radius:2px}
.battery b{display:block;width:75%;height:100%;background:currentColor;border-radius:1px}
.scroll{height:calc(100% - 43px);overflow:auto;overscroll-behavior:contain;scrollbar-width:none;padding:15px 20px 132px}
.scroll::-webkit-scrollbar{display:none}
.head{display:flex;align-items:flex-start;justify-content:space-between;gap:8px;margin-bottom:26px}
.head h2{font-size:31px;line-height:1.12;font-weight:830;letter-spacing:-1.2px;margin:3px 0 9px;color:var(--ink)}
.head p{font-size:12px;line-height:1.5;color:var(--sub);margin:0}
.head-actions{display:flex;align-items:center;gap:8px;padding-top:4px}
.head-circle{width:39px;height:39px;border-radius:50%;background:var(--surface);border:1px solid var(--stroke);color:var(--sub-strong);display:grid;place-items:center;box-shadow:0 3px 10px rgba(0,0,0,.02)}
.head-circle svg{width:17px;height:17px}
.searchlabel{display:flex;align-items:center;justify-content:space-between;margin-bottom:13px}
.searchlabel h3{margin:0;font-size:15px;font-weight:760;letter-spacing:-.3px}
.searchlabel small{font-size:11px;color:var(--sub)}
.filters{display:flex;gap:8px;overflow-x:auto;scrollbar-width:none;margin:0 -20px 24px;padding:0 20px 2px}
.filters::-webkit-scrollbar{display:none}
.filter{border:1px solid var(--stroke);white-space:nowrap;background:var(--surface);border-radius:99px;min-height:38px;padding:0 11px;color:var(--sub-strong);font-size:11.5px;font-weight:700;display:flex;align-items:center;gap:6px}
.filter.active{background:#29272b;border-color:#29272b;color:white}
.filter svg{width:14px;height:14px}
.cards{display:flex;flex-direction:column;gap:15px}
.offer{position:relative;overflow:hidden;border:1px solid var(--stroke);border-radius:26px;background:var(--surface);padding:19px 19px 18px;box-shadow:var(--shadow);color:var(--ink)}
.offer.highlight{background:linear-gradient(126deg,var(--peach-1) 0%, #fff0eb 50%,var(--peach-2) 100%);border:1px solid #f5d8d1;box-shadow:0 13px 34px rgba(176,93,81,.085)}
.offer.highlight:before{content:"";position:absolute;width:210px;height:210px;right:-88px;top:-100px;border:1px solid rgba(255,255,255,.82);border-radius:50%;box-shadow:0 0 0 26px rgba(255,255,255,.16),0 0 0 58px rgba(255,255,255,.10);pointer-events:none}
.offer-head{position:relative;display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:19px}
.offer-tag{display:inline-flex;align-items:center;gap:7px;font-size:11px;font-weight:760;color:var(--coral)}
.offer-tag-icon{width:27px;height:27px;display:grid;place-items:center;border-radius:10px;background:rgba(255,255,255,.64);color:var(--coral)}
.offer-tag-icon svg{width:15px;height:15px}
.offer-tag.neutral{color:var(--sub-strong)}.offer-tag.neutral .offer-tag-icon{background:var(--muted-bg);color:var(--sub-strong)}
.offer-badge{border:1px solid rgba(255,255,255,.8);background:rgba(255,255,255,.70);border-radius:99px;display:inline-flex;align-items:center;gap:6px;font-size:10px;padding:7px 10px;color:#a36559;font-weight:760}
.offer-badge .dot{height:6px;width:6px;border-radius:50%;background:#df8372}
.offer h4{position:relative;font-size:23px;font-weight:830;line-height:1.2;letter-spacing:-.7px;margin:0 0 6px}
.offer-sub{position:relative;font-size:11px;line-height:1.55;color:var(--sub-strong);margin:0}
.offer.highlight .offer-sub{color:#9b7771}
.price-row{display:flex;align-items:baseline;gap:6px;margin:19px 0 2px;position:relative}
.currency{font-weight:800;font-size:17px;transform:translateY(-2px)}
.price-value{font-size:40px;line-height:1.12;letter-spacing:-2px;font-weight:850;font-variant-numeric:tabular-nums}
.price-suffix{font-size:12px;color:var(--sub-strong);font-weight:600}
.cycle-title{display:flex;justify-content:space-between;align-items:center;font-size:11px;font-weight:770;color:var(--sub-strong);margin:17px 0 10px}
.cycle-title small{font-size:10px;font-weight:500;color:var(--sub)}
.cycle-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:7px;position:relative}
.cycle{height:33px;border:1px solid var(--stroke);border-radius:100px;color:var(--sub-strong);background:rgba(255,255,255,.76);font-size:11px;font-weight:670;white-space:nowrap}
.cycle.active{background:#29272b;color:#fff;border-color:#29272b;box-shadow:0 4px 9px rgba(36,34,38,.08)}
.offline-list{border-top:1px solid var(--stroke);padding-top:17px;margin-top:17px;display:flex;flex-direction:column;gap:12px}
.highlight .offline-list{border-color:rgba(168,106,98,.18)}
.feature{display:flex;align-items:flex-start;gap:10px;font-size:12px;line-height:1.5;font-weight:590;color:var(--ink)}
.feature svg{width:15px;height:15px;margin-top:1px;stroke-width:2.1;color:var(--coral)}
.offer-foot{display:flex;align-items:center;gap:12px;margin-top:18px}
.buy{background:var(--cta);color:var(--cta-ink);border:0;border-radius:16px;min-height:45px;padding:0 15px;display:flex;align-items:center;justify-content:center;gap:7px;font-size:13px;font-weight:760;flex:1;box-shadow:0 7px 17px rgba(26,24,29,.11)}
.buy svg{width:16px;height:16px;stroke-width:2.1}.buy:hover{filter:brightness(1.08)}.buy:active{transform:scale(.992)}
/* Every plan uses the same card template. Only surface color and badges vary. */
.cycle-static{display:inline-flex;align-items:center;justify-content:center;width:100%;padding:0 18px;grid-column:1 / 3;cursor:default}
.offer:not(.highlight){box-shadow:0 7px 25px rgba(38,35,45,.025)}
.offer:not(.highlight) .offer-tag-icon{border:1px solid var(--stroke)}
.empty-state{text-align:center;border:1px dashed var(--stroke-strong);border-radius:24px;padding:38px 16px;color:var(--sub);font-size:13px;background:var(--surface)}
.sample-note{margin:18px 5px 0;text-align:center;font-size:10px;color:var(--sub);line-height:1.7}
.bottomnav{position:absolute;left:13px;right:13px;bottom:24px;z-index:8;display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:0;padding:5px;background:var(--nav-bg);backdrop-filter:blur(22px) saturate(1.15);-webkit-backdrop-filter:blur(22px) saturate(1.15);border:1px solid rgba(228,226,231,.88);border-radius:32px;box-shadow:0 8px 26px rgba(40,37,44,.09),0 1px 5px rgba(40,37,44,.025)}
.nav-item{height:55px;min-width:0;display:flex;align-items:center;justify-content:center;flex-direction:column;gap:4px;border:0;border-radius:27px;background:transparent;color:#777d83;font-size:10px;font-weight:640;line-height:1}
.nav-item svg{width:20px;height:20px}.nav-item.active{background:var(--nav-active);color:var(--coral)}
.home-bar{position:absolute;bottom:9px;left:50%;transform:translateX(-50%);width:109px;height:4px;border-radius:3px;background:#303137;z-index:9}
.toast{position:absolute;z-index:28;top:60px;left:44px;right:44px;text-align:center;padding:12px 13px;border-radius:14px;background:rgba(28,27,32,.93);color:white;font-size:12px;line-height:1.5;opacity:0;transform:translateY(-8px);pointer-events:none;transition:all .18s}.toast.show{opacity:1;transform:translateY(0)}
[data-theme="dark"]{color-scheme:dark;--paper:#151519;--ink:#f4f2f2;--sub:#a4a4aa;--sub-strong:#c0bec3;--stroke:#33343a;--stroke-strong:#4b4b52;--surface:#222227;--muted-bg:#2d2d33;--coral:#ff9c8e;--coral-soft:#423238;--peach-1:#433238;--peach-2:#382f36;--nav-bg:rgba(40,40,46,.91);--nav-active:#583d42;--cta:#f3e7e4;--cta-ink:#2d2529;--shadow:0 10px 32px rgba(0,0,0,.12)}
[data-theme="dark"] .offer.highlight{background:linear-gradient(125deg,#463238 0%,#3c3037 60%,#332e35);border-color:#704f53;box-shadow:0 12px 27px rgba(0,0,0,.12)}
[data-theme="dark"] .offer.highlight:before{opacity:.23}
[data-theme="dark"] .offer.highlight .offer-sub{color:#d8b4b0}
[data-theme="dark"] .offer-badge{background:#634b4f;color:#f4d5ce;border-color:#745b5d}
[data-theme="dark"] .offer-tag-icon{background:#5b4147}
[data-theme="dark"] .cycle{background:#302e34;border-color:#51444b;color:#e5cfcf}
[data-theme="dark"] .cycle.active{background:#eee2e2;border-color:#eee2e2;color:#29262a}
[data-theme="dark"] .offer.highlight .offline-list{border-color:#614950}

[data-theme="dark"] .filter.active{background:#eee3e3;color:#29262b;border-color:#eee3e3}
[data-theme="dark"] .nav-item{color:#adaeb4}
[data-theme="dark"] .nav-item.active{color:#ffab9b;background:#52393d}
[data-theme="dark"] .home-bar{background:#d4d2d6}
[data-theme="dark"] .bottomnav{border-color:#46464e;box-shadow:0 8px 24px rgba(0,0,0,.32)}
[data-theme="dark"] .battery{color:#e5e5e7}
[data-theme="dark"] .review-controls button{background:#302f35;border-color:#45434a;color:#ddd}
[data-theme="dark"] .review-controls button.active{background:#efe0dc;color:#272429}
@media(max-width:760px){
 body{background:var(--paper)}
 .workspace{display:block;min-height:100dvh;padding:0}
 .review{display:none}
 .device{width:100%;height:100dvh;min-height:600px;padding:0;background:var(--paper);border:0;border-radius:0;box-shadow:none}
 .screen{border-radius:0}
 .statusbar{height:47px;padding:0 27px 7px}
 .scroll{height:calc(100% - 47px);padding:13px 21px 138px}
 .bottomnav{bottom:calc(18px + env(safe-area-inset-bottom,0px))}
 .home-bar{bottom:calc(5px + env(safe-area-inset-bottom,0px))}
}
@media(max-width:340px){.scroll{padding-left:16px;padding-right:16px}.head h2{font-size:28px}.offer{padding-left:16px;padding-right:16px}.cycle{font-size:10px}.offer-foot{gap:4px}}
@media(prefers-reduced-motion:reduce){.toast{transition:none}}

/* Data-driven UI; no automatic recommendation or marketing labels. */
.cards .offer[hidden]{display:none}
.offer-no-price{font-size:13px;font-weight:700;color:var(--sub-strong);margin:20px 0 8px}
.no-feature{font-size:12px;line-height:1.7;color:var(--sub);font-weight:500}
.offer-tag{letter-spacing:0}
.data-import{display:none;margin:16px 0 0;background:var(--muted-bg);border:1px solid var(--stroke);border-radius:18px;padding:13px 14px;font-size:11px;color:var(--sub-strong)}
.data-import summary{font-weight:750;color:var(--ink);cursor:pointer}
.data-import p{line-height:1.6;margin:10px 0;font-size:11px}
.data-import textarea{display:block;box-sizing:border-box;width:100%;min-height:136px;resize:vertical;outline:none;padding:10px;border-radius:12px;background:var(--surface);color:var(--ink);border:1px solid var(--stroke);font-size:11px;line-height:1.5}
.import-actions{display:flex;flex-wrap:wrap;gap:8px;margin-top:10px}
.import-actions button{border:1px solid var(--stroke);border-radius:12px;padding:9px 12px;background:var(--surface);color:var(--ink);font-size:11px;font-weight:700}
.import-actions #load-backend{background:var(--cta);color:var(--cta-ink);border-color:var(--cta)}
.debug-mode .data-import{display:block}

/* V9: all cards share one structure; recommendation is a visual-only demo placeholder. */
.searchlabel{margin-bottom:18px}
.offer-head{margin-bottom:19px}
.offer-spec-chip{position:relative;display:inline-flex;flex:0 0 auto;align-items:center;justify-content:center;padding:7px 10px;border-radius:999px;background:rgba(255,255,255,.68);border:1px solid rgba(196,177,175,.30);color:#8f625b;font-size:11px;font-weight:760;font-variant-numeric:tabular-nums;white-space:nowrap}
.offer:not(.highlight) .offer-spec-chip{background:#f7f7f8;color:#666771;border-color:#ecebf0}
.offer-sub{max-width:100%;font-size:12px;line-height:1.65;color:#78747c;margin:0}
.offer.highlight .offer-sub{color:#986e67}
.offer-device{display:inline-flex;align-items:center;gap:6px;margin-top:9px;color:#756d74;font-size:11px;line-height:1.45;font-weight:610}
.offer-device svg{width:15px;height:15px;stroke-width:1.8}
.price-row{margin-top:19px}
.no-feature-gap{margin-top:17px}
[data-theme="dark"] .offer-spec-chip{background:rgba(255,255,255,.11);border-color:#70565c;color:#f3c3b8}
[data-theme="dark"] .offer:not(.highlight) .offer-spec-chip{background:#2b2d35;border-color:#43444e;color:#e2dbe0}
[data-theme="dark"] .offer-device{color:#d5b4b1}

.offer-specs{display:flex;align-items:center;flex-wrap:wrap;gap:8px;margin-top:12px;margin-bottom:1px}
.spec-item{display:inline-flex;align-items:center;gap:5px;padding:6px 9px;border-radius:10px;color:var(--sub-strong);font-size:11px;font-weight:650;border:1px solid rgba(190,175,176,.26);background:rgba(255,255,255,.48)}
.spec-item svg{width:14px;height:14px;stroke-width:1.8}
.offer:not(.highlight) .spec-item{background:var(--muted-bg)}
.offer-spec-chip.is-recommended{color:#a74738;background:#fff6f2;border-color:#f4d0c7;box-shadow:0 2px 8px rgba(198,101,83,.06)}
[data-theme="dark"] .spec-item{color:#ddd3d5;background:rgba(255,255,255,.06);border-color:#625157}
[data-theme="dark"] .offer-spec-chip.is-recommended{background:#6c4546;color:#ffe2d9;border-color:#966262}

/* V12: Larger, genuinely prominent pricing at top-right. Recommended goes left. */
.offer-main{position:relative;display:flex;align-items:flex-start;gap:10px}
.offer-identity{flex:1 1 auto;min-width:0}
/* Recommended is a non-flow badge outside the clipped card.
   Recommended and ordinary plans therefore start their titles and prices
   at precisely the same Y coordinate; no blank placeholder on normal plans. */
.offer-shell{position:relative;min-width:0}
.offer-recommend-flag{position:absolute;z-index:4;top:0;left:19px;
  transform:translateY(-50%);display:inline-flex;align-items:center;
  padding:5px 11px;border-radius:999px;background:#fff5f1;
  color:#a74738;border:1px solid #f2cdc3;box-shadow:0 3px 10px rgba(159,73,58,.12);
  font-size:10px;font-weight:800;line-height:1.2;white-space:nowrap;pointer-events:none}
[data-theme="dark"] .offer-recommend-flag{background:#553234;color:#ffe4de;border-color:#95646a}

.offer-identity h4{margin:0 0 7px;font-size:20px;line-height:1.22;letter-spacing:-.5px;overflow-wrap:anywhere}
.offer-identity .offer-sub{margin:0;font-size:11.5px;line-height:1.5;overflow-wrap:anywhere}
.offer-price-side{width:49%;max-width:181px;flex:0 0 49%;min-width:0;display:flex;align-items:flex-end;flex-direction:column;gap:4px;text-align:right}
.offer-price-side .price-row{margin:0;display:flex;align-items:baseline;justify-content:flex-end;gap:2px;white-space:nowrap;width:100%;max-width:100%;overflow:visible}
.offer-price-side .currency{font-size:16px;font-weight:790;transform:none}
.offer-price-side .price-value{font-size:clamp(32px,9.5vw,40px);letter-spacing:-1.6px;line-height:1.10;font-weight:870;white-space:nowrap}
.offer-price-side .price-row.long-price .price-value{font-size:clamp(25px,7.6vw,32px);letter-spacing:-1.25px}
.offer-price-side .price-row.very-long-price .price-value{font-size:clamp(20px,6.6vw,28px);letter-spacing:-.8px}
.offer-price-side .price-suffix{font-size:11px;font-weight:650;color:var(--sub);margin-top:2px}
.offer-price-side .offer-no-price{margin:3px 0 0;line-height:1.4;text-align:right}
.offer-specs{margin-top:16px}
.cycle-title{margin-top:18px}
.offer-foot{margin-top:17px}
@media(max-width:340px){
  .offer-main{gap:7px}
  .offer-identity h4{font-size:18px}
  .offer-price-side{width:50%;flex-basis:50%}
  .offer-price-side .price-value{font-size:32px;letter-spacing:-1.2px}
  .offer-price-side .price-row.long-price .price-value{font-size:26px}
  .offer-price-side .price-row.very-long-price .price-value{font-size:21px}
}

/* V15: recommended is an INSIDE top-right overlay, never on the border.
   Price aligns below that reserved top-right zone on every card, regardless
   of whether a recommendation badge exists. No change to title flow. */
.offer-main{align-items:flex-start}
.offer-recommend-flag{
  top:13px;right:18px;left:auto;transform:none;
  padding:5px 10px;box-shadow:none;
  border-color:#f1d4ce;background:#fff9f6;
}
.offer-price-side{padding-top:34px;box-sizing:border-box;align-self:flex-start}
@media(max-width:340px){
  .offer-recommend-flag{top:12px;right:15px}
  .offer-price-side{padding-top:34px}
}

</style>
</head>
<body>
<svg xmlns="http://www.w3.org/2000/svg" aria-hidden="true" style="position:absolute;width:0;height:0;overflow:hidden">
 <symbol id="ico-crown" viewBox="0 0 24 24"><path d="m2 8 5 4 5-7 5 7 5-4-2 11H4L2 8Z"/><path d="M4 22h16"/></symbol>
 <symbol id="ico-check" viewBox="0 0 24 24"><path d="m5 12 4.2 4.2L19 6.5"/></symbol>
 <symbol id="ico-arrow" viewBox="0 0 24 24"><path d="M4 12h15m-6-6 6 6-6 6"/></symbol>
 <symbol id="ico-chevron" viewBox="0 0 24 24"><path d="m9 5 7 7-7 7"/></symbol>
 <symbol id="ico-clock" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></symbol>
 <symbol id="ico-box" viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/></symbol>
 <symbol id="ico-bolt" viewBox="0 0 24 24"><path d="m13 2-9 12h7l-1 8 10-12h-8l1-8Z"/></symbol>
 <symbol id="ico-home" viewBox="0 0 24 24"><path d="m3 10 9-7 9 7v11a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1V11Z"/></symbol>
 <symbol id="ico-server" viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="7" rx="2"/><rect x="3" y="14" width="18" height="7" rx="2"/><path d="M7 6.5h.01M7 17.5h.01M11 6.5h6M11 17.5h6"/></symbol>
 <symbol id="ico-user" viewBox="0 0 24 24"><circle cx="12" cy="7" r="4"/><path d="M4 21v-2a8 8 0 0 1 16 0v2"/></symbol>
<symbol id="ico-device" viewBox="0 0 24 24"><rect x="3" y="4" width="14" height="12" rx="2"/><path d="M8 20h5m-2-4v4"/><rect x="18" y="8" width="4" height="11" rx="1"/></symbol>
 <symbol id="ico-moon" viewBox="0 0 24 24"><path d="M20 15.5A9 9 0 0 1 8.5 4 9 9 0 1 0 20 15.5Z"/></symbol>
 <symbol id="ico-sun" viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></symbol>
 <symbol id="ico-close" viewBox="0 0 24 24"><path d="M5 5l14 14M19 5 5 19"/></symbol>
 <symbol id="ico-bag" viewBox="0 0 24 24"><path d="M4 7h16l-1 14H5L4 7Z"/><path d="M9 8V5a3 3 0 0 1 6 0v3"/></symbol>
</svg>
<div class="workspace">
 <aside class="review">
  <div class="review-eyebrow">LITCHI / ELEGANT DESIGN</div>
  <h1>套餐订阅<br>标签定位 · V15</h1>
  <p>保留套餐名称、价格并排布局。推荐徽标位于卡片内部右上角，不再跨越边框。所有卡片的价格保持右侧固定起点；一次性套餐仍只有一个购买按钮。</p>
  <div class="review-controls"><button id="light-btn" class="active">浅色模式</button><button id="dark-btn">深色模式</button></div>
  <h4>本版设计规范</h4>
  <div class="spec"><i class="spec-swatch" style="background:#fffefd"></i>背景色<strong>#FFFEFD</strong></div>
  <div class="spec"><i class="spec-swatch" style="background:#ffe9e4"></i>珊瑚重点卡<strong>视觉演示</strong></div>
  <div class="spec"><i class="spec-swatch" style="background:#252429"></i>购买按钮<strong>石墨黑</strong></div>
  <div class="spec"><i class="spec-swatch" style="background:#fae7e2"></i>选中状态<strong>荔枝红</strong></div>
  <div class="review-note">推荐仅作视觉占位；徽标独立定位，不影响套餐标题、价格的对齐。后台推荐规则尚未启用。开发调试可在网址后添加 ?dev=1 导入套餐数据。</div>
 </aside>
 <div class="device"><div class="screen" id="screen">
  <div class="statusbar"><span>9:41</span><div class="camera"></div><span class="status-sigs"><svg style="width:17px;height:14px;stroke-width:2"><path d="m2 12 3-3m2 3V6m2 6V3m2 9V1"/></svg><svg style="width:15px;height:14px"><path d="M1 5q6-7 13 0M4 8q3.5-4 7 0M7 11h.01"/></svg><i class="battery"><b></b></i></span></div>
  <main class="scroll" id="scroller">
   <header class="head"><div><h2>套餐订阅</h2><p>选择适合你的连接与流量方案</p></div><div class="head-actions"><button class="head-circle" id="theme-toggle" aria-label="切换深浅色主题" title="切换深浅色主题"><svg><use href="#ico-moon"/></svg></button></div></header>
   <div class="searchlabel"><h3>可购买套餐</h3><small id="count">0 个方案</small></div>
   <div class="filters" id="filters" aria-label="套餐分类">
    <button type="button" class="filter active" data-filter="all" aria-pressed="true"><svg><use href="#ico-box"/></svg>全部</button>
    <button type="button" class="filter" data-filter="recurring" aria-pressed="false"><svg><use href="#ico-clock"/></svg>周期性</button>
    <button type="button" class="filter" data-filter="once" aria-pressed="false"><svg><use href="#ico-bag"/></svg>一次性</button>
   </div>
   <!-- 套餐完全由下面的后台兼容 JSON 驱动，不写死营销名称、描述或价格。 -->
   <section class="cards" id="cards" aria-label="可购买套餐"></section>
   <div id="empty" class="empty-state" hidden>当前分类暂无可购买套餐</div>
   <details class="data-import" id="data-import">
     <summary>开发预览：导入真实后台套餐 JSON</summary>
     <p>仅在本浏览器页面解析，不发送数据。支持 /user/plan/fetch 返回的 JSON（data 数组）或直接传套餐数组。请勿粘贴 Token、密码及用户资料。</p>
     <textarea id="backend-json" rows="8" spellcheck="false" placeholder='例如：{"data":[{"id":1,"name":"实际套餐名","month_price":2900,"transfer_enable":100,"show":1,"content":"真实权益说明"}]}'></textarea>
     <div class="import-actions"><button type="button" id="load-backend">本地载入套餐</button><button type="button" id="restore-demo">恢复结构示例</button></div>
     <p id="import-result" role="status" aria-live="polite"></p>
   </details>
  </main>
  <nav class="bottomnav" aria-label="底部导航"><button class="nav-item" data-nav="连接"><svg><use href="#ico-home"/></svg>连接</button><button class="nav-item" data-nav="节点"><svg><use href="#ico-server"/></svg>节点</button><button class="nav-item active" data-nav="套餐" aria-current="page"><svg><use href="#ico-crown"/></svg>套餐</button><button class="nav-item" data-nav="我的"><svg><use href="#ico-user"/></svg>我的</button></nav>
  <div class="home-bar"></div>
  <div class="toast" id="toast" role="status" aria-live="polite"></div>
 </div></div>
</div>
<script>
(() => {
  // These examples are schematic and deliberately labelled: not real plans.
  const EXAMPLES = [
    {id:901, name:'套餐示例 A（非真实）', transfer_enable:200, month_price:2900, quarter_price:7900, year_price:27900,
      content:'此处展示后台套餐描述的第一行\n后台说明示例：多地区节点\n后台说明示例：详细使用规则', device_limit:3, show:1},
    {id:902, name:'套餐示例 B（非真实）', transfer_enable:100, month_price:1900, quarter_price:4200, half_year_price:8000,
      content:'此处展示第二款套餐的真实描述\n后台说明示例：具体服务内容', show:1},
    {id:903, name:'一次性示例（非真实）', transfer_enable:50, onetime_price:1200,
      content:'一次性套餐简介（演示）\n套餐权益条目 A（演示）\n套餐权益条目 B（演示）', show:1}
  ];
  const PERIODS = [
    ['month_price','月付','/ 月'], ['quarter_price','季付','/ 季'],
    ['half_year_price','半年付','/ 半年'], ['year_price','年付','/ 年'],
    ['two_year_price','两年付','/ 两年'], ['three_year_price','三年付','/ 三年']
  ];
  let planList = [];
  let activeFilter = 'all';
  let currencySymbol = '¥'; // UI preview default; production uses controller.currencySymbol.
  let sourceIsDemo = true;
  const selectedCycleById = new Map();
  const cardContainer = document.getElementById('cards');
  const count = document.getElementById('count');
  let toastTimer;

  const icon = key => {
    const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
    const use=document.createElementNS('http://www.w3.org/2000/svg','use');
    use.setAttribute('href', '#ico-'+key);
    svg.appendChild(use);return svg;
  };
  function el(tag, className, content) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (content !== undefined) node.textContent = content; // Never insert panel text via innerHTML.
    return node;
  }
  function positiveCents(x) {
    const n=Number(x);return Number.isSafeInteger(n)&&n>0?n:null;
  }
  function parsedDescription(x) {
    if (x==null||String(x).trim()==='') return [];
    const raw=String(x)
      .replace(/<!--[\s\S]*?-->/g,'')
      .replace(/<script\b[^>]*>[\s\S]*?<\/script\s*>/gi,'')
      .replace(/<style\b[^>]*>[\s\S]*?<\/style\s*>/gi,'')
      .replace(/<br\s*\/?\s*>/gi,'\n')
      .replace(/<\/\s*(?:p|li|div|ul|ol|h[1-6])\s*>/gi,'\n');
    const parsed = new DOMParser().parseFromString(raw,'text/html');
    return (parsed.body.textContent||'').split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
  }
  function parsePlan(raw) {
    if (!raw || typeof raw!=='object') return null;
    // Mirrors RemotePlan.fromJson + ModelMappers.toPlan in the repository.
    const periods = PERIODS.map(([key,label,suffix])=>({key,label,suffix,cents:positiveCents(raw[key])})).filter(v=>v.cents!==null);
    const oneTimePrice=positiveCents(raw.onetime_price);
    const kind=periods.length?'recurring':oneTimePrice!==null?'once':'unavailable';
    const id = raw.id === undefined ? '' : String(raw.id);
    const name = String(raw.name??'').trim();
    // In panel data, show=0 marks a hidden plan. Do not show unlisted plans.
    if (!name || Number(raw.show??1)===0) return null;
    const cap=Number(raw.transfer_enable ?? 0);
    const capacity=Number.isFinite(cap)&&cap>0 ? (cap>=1024 ? `${Math.round(cap/1024)} TB` : `${Math.round(cap)} GB`) : '';
    const quotaGb=Number.isFinite(cap)&&cap>0?cap:null;
    const deviceCount=Number(raw.device_limit);
    const soldOut=raw.capacity_limit!==undefined && raw.capacity_limit!==null && Number(raw.capacity_limit)===0;
    const description=parsedDescription(raw.content??raw.description);
    return {id,name,kind,periods,once:oneTimePrice,capacity,quotaGb,
      deviceLimit:Number.isInteger(deviceCount)&&deviceCount>0?deviceCount:null,
      soldOut,summary:description[0]??'',features:description.slice(1),selected:null};
  }
  function normalizedList(payload) {
    let list=payload;
    if (!Array.isArray(list)) list = payload?.data;
    if (!Array.isArray(list)) list = payload?.data?.data;
    if (!Array.isArray(list)) throw new Error('未找到套餐数组。应为 {"data":[...]} 或直接传入数组。');
    return list.map(parsePlan).filter(Boolean);
  }
  function chooseCycle(plan) {
    const prev=selectedCycleById.get(plan.id);
    return plan.periods.find(v=>v.key===prev)||plan.periods[0]||null;
  }
  function formatAmount(cents){return (cents/100).toFixed(2)}

  function makeCard(plan) {
    // Recommended is a DEMO visual only. No ranking or guessed marketing claims.
    const isRecommended=sourceIsDemo && plan.id==='901';
    const period=plan.kind==='recurring'?chooseCycle(plan):null;
    const cents=period?.cents??plan.once;
    const card=el('article','offer'+(isRecommended?' highlight':''));
    card.dataset.kind=plan.kind;
    card.dataset.plan=plan.id;

    const main=el('div','offer-main');
    const identity=el('div','offer-identity');
    identity.appendChild(el('h4','',plan.name));
    if (plan.summary) identity.appendChild(el('p','offer-sub',plan.summary));

    const priceSide=el('div','offer-price-side');
    if (cents !== null) {
      const price=el('div','price-row');
      const amount=formatAmount(cents);
      if(amount.length>=9) price.classList.add('very-long-price');
      else if(amount.length>=7) price.classList.add('long-price');
      price.append(el('span','currency',currencySymbol),el('span','price-value',amount));
      priceSide.appendChild(price);
      priceSide.appendChild(el('span','price-suffix',
        plan.kind==='recurring'?period.suffix:'一次性'));
    } else priceSide.appendChild(el('p','offer-no-price','价格待公布'));
    main.append(identity,priceSide);
    card.appendChild(main);

    // Specifications are informative, never additional purchase actions.
    if (plan.capacity || plan.deviceLimit!==null) {
      const specs=el('div','offer-specs');
      if (plan.capacity) {
        const quota=el('span','spec-item');
        quota.append(icon('box'),el('span','',`流量 ${plan.capacity}`));
        specs.appendChild(quota);
      }
      if (plan.deviceLimit!==null) {
        const devices=el('span','spec-item');
        devices.append(icon('device'),el('span','',`设备 ${plan.deviceLimit} 台`));
        specs.appendChild(devices);
      }
      card.appendChild(specs);
    }

    // Only recurring plans have a selectable billing period.
    // One-time plans have exactly one actionable CTA, at the card bottom.
    if (plan.kind==='recurring' && plan.periods.length) {
      const cycleHeading=el('div','cycle-title');
      cycleHeading.append(el('span','','购买周期'));
      card.appendChild(cycleHeading);
      const cycleGrid=el('div','cycle-grid');
      cycleGrid.setAttribute('aria-label',`${plan.name}购买周期`);
      for (const item of plan.periods) {
        const btn=el('button','cycle'+(period?.key===item.key?' active':''),item.label);
        btn.type='button';
        btn.setAttribute('aria-pressed',String(period?.key===item.key));
        btn.addEventListener('click',()=>{
          selectedCycleById.set(plan.id,item.key);render();
        });
        cycleGrid.appendChild(btn);
      }
      card.appendChild(cycleGrid);
    }

    if (plan.features.length) {
      const features=el('div','offline-list');
      for(const benefit of plan.features) {
        const line=el('div','feature');
        line.append(icon('check'),el('span','',benefit));
        features.appendChild(line);
      }
      card.appendChild(features);
    }
    const foot=el('div','offer-foot');
    const btn=el('button','buy',plan.soldOut?'已售罄':cents===null?'暂不可购买':'选择此套餐');
    btn.type='button';btn.disabled=plan.soldOut||cents===null;
    if(!btn.disabled)btn.appendChild(icon('arrow'));
    btn.addEventListener('click',()=>toast('HTML 仅用于设计预览，不创建订单'));
    foot.appendChild(btn);card.appendChild(foot);
    const shell=el('div','offer-shell');
    shell.appendChild(card);
    if (isRecommended) {
      // Pinned inside the card's top-right corner, clear of the border.
      // It never shifts the title or the fixed price area.
      shell.appendChild(el('span','offer-recommend-flag','★ 推荐'));
    }
    return shell;
  }
  function render(){
    const shown=planList.filter(p=>activeFilter==='all'||p.kind===activeFilter);
    cardContainer.replaceChildren(...shown.map(p=>makeCard(p)));
    count.textContent=`共 ${shown.length} 个方案`;
    document.getElementById('empty').hidden=shown.length!==0;
    for (const btn of document.querySelectorAll('[data-filter]')) {
      const selected=btn.dataset.filter===activeFilter;
      btn.classList.toggle('active',selected);
      btn.setAttribute('aria-pressed',String(selected));
    }
  }
  function toast(message) {
    const box=document.getElementById('toast');box.textContent=message;box.classList.add('show');
    clearTimeout(toastTimer);toastTimer=setTimeout(()=>box.classList.remove('show'),2500);
  }
  document.querySelectorAll('[data-filter]').forEach(btn=>btn.addEventListener('click',()=>{
    activeFilter=btn.dataset.filter;
    render();
  }));
  document.querySelectorAll('[data-nav]').forEach(b=>b.addEventListener('click',()=>{
    if(b.dataset.nav!=='套餐') toast('这里仅是套餐页 HTML 结构预览');
  }));
  function theme(isDark){
    document.documentElement.setAttribute('data-theme',isDark?'dark':'light');
    document.querySelectorAll('.review-controls button').forEach(b=>b.classList.toggle('active',b.id===(isDark?'dark-btn':'light-btn')));
    document.querySelector('#theme-toggle use').setAttribute('href',isDark?'#ico-sun':'#ico-moon');
  }
  document.getElementById('light-btn').addEventListener('click',()=>theme(false));
  document.getElementById('dark-btn').addEventListener('click',()=>theme(true));
  document.getElementById('theme-toggle').addEventListener('click',()=>theme(document.documentElement.getAttribute('data-theme')!=='dark'));
  document.getElementById('load-backend').addEventListener('click',()=>{
    const result=document.getElementById('import-result');
    try {
      const input=JSON.parse(document.getElementById('backend-json').value);
      const imported=normalizedList(input);
      planList=imported;sourceIsDemo=false;activeFilter='all';selectedCycleById.clear();render();
      result.textContent=`成功加载 ${imported.length} 个可显示套餐（show=0 或无名称的套餐不显示）。`;
      document.getElementById('scroller').scrollTo({top:0,behavior:'smooth'});
    } catch(error) {result.textContent='载入失败：'+String(error?.message||error)}
  });
  document.documentElement.classList.toggle('debug-mode', new URLSearchParams(window.location.search).has('dev'));
  document.getElementById('restore-demo').addEventListener('click',()=>{
    planList=normalizedList(EXAMPLES);sourceIsDemo=true;selectedCycleById.clear();render();
    document.getElementById('import-result').textContent='已恢复结构演示数据';
  });
  planList=normalizedList(EXAMPLES);render();
})();
</script>
</body>
</html>

```


## lib/v3/pages/v3_dashboard_page.dart

```dart
import 'dart:async';
import 'dart:math' as math;
import 'dart:ui' show ImageFilter;
import 'package:material_ui/material_ui.dart';
import 'package:flutter/foundation.dart';

import '../../app/app_controller.dart';
import '../../app/core_controller.dart';
import '../../app/plan_presentation.dart';
import '../../shared/models/app_models.dart';
import '../theme/v3_palette.dart';
import '../theme/v3_motion.dart';
import '../ui/v3_components.dart';
import '../ui/v3_bottom_dock.dart';
import '../ui/v3_dashboard_alerts.dart';
import '../ui/v3_html_phone_notice.dart';
import '../ui/v3_latency_tier.dart';
import '../ui/v3_locale_copy.dart';
import '../ui/v3_mobile_components.dart';
import '../ui/v3_node_picker.dart';
import '../ui/v3_toast.dart';
import '../ui/v3_node_tags.dart';
import '../ui/v3_layout.dart';
import '../ui/v3_notice_bar.dart';
import '../ui/v3_notice_carousel.dart';
import '../ui/v3_plan_labels.dart';
import '../ui/v3_world_map.dart';
import '../../shared/theme/app_icons.dart';

/// One connection page: the desktop rail must never add a second Home route.
class V3DashboardPage extends StatelessWidget {
  const V3DashboardPage({super.key});

  @override
  Widget build(BuildContext context) {
    final controller = AppScope.of(context);
    // Only a confirmed account without a plan sees the purchase guidance.
    final confirmedNoPlan =
        !controller.isInitialLoading && controller.hasConfirmedNoPlan;
    final phone = v3UsesMergedConnectionCard(defaultTargetPlatform);
    final scroll = SingleChildScrollView(
      physics: const AlwaysScrollableScrollPhysics(),
      // Phones: the map is full-bleed and the sheet owns its own insets, so
      // the page contributes nothing but the dock clearance.
      padding: phone
          ? EdgeInsets.only(bottom: V3BottomDock.clearance(context))
          : V3Layout.pageInsets,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: V3Entrance.wave([
          if (phone)
            // The phone drops the page header entirely: the dot map and the
            // floating notice own the top of the screen instead.
            const SizedBox(height: 6)
          else ...[
            // Desktop: the rotating image card when the backend ships
            // updates, otherwise the slim ticker above the workspace.
            if (controller.updateInfo != null)
              V3NoticeCarousel(controller: controller)
            else
              V3NoticeBar(controller: controller),
            V3DashboardAlerts(controller: controller),
          ],
          if (confirmedNoPlan)
            Padding(
              padding: phone
                  ? const EdgeInsets.fromLTRB(16, 12, 16, 0)
                  : EdgeInsets.zero,
              child: _NoPlanDashboardPanel(controller: controller),
            )
          else if (phone)
            _MobileConnectSection(controller: controller)
          else
            _DesktopWorkspace(controller: controller),
        ]),
      ),
    );
    return phone ? V3MobileBackdrop(child: scroll) : scroll;
  }
}

/// Purpose-built empty state without changing the connected dashboard layout.
class _NoPlanDashboardPanel extends StatelessWidget {
  const _NoPlanDashboardPanel({required this.controller});
  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final canBuy = isPageEnabled(AppPage.shop);
    return _DashboardCard(
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 20),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(AppIcons.package, size: 34, color: p.inkMuted),
            const SizedBox(height: 12),
            Text(
              v3Copy(
                context,
                zh: '当前没有可用套餐',
                en: 'No active plan',
                tw: '目前沒有可用方案',
              ),
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.titleLarge,
            ),
            const SizedBox(height: 8),
            Text(
              v3Copy(
                context,
                zh: canBuy ? '选择套餐后即可开始连接。' : '请联系服务商开通套餐。',
                en: canBuy
                    ? 'Choose a plan to start connecting.'
                    : 'Contact your provider to activate a plan.',
                tw: canBuy ? '選擇方案後即可開始連線。' : '請聯絡服務商開通方案。',
              ),
              textAlign: TextAlign.center,
              style: TextStyle(color: p.inkMuted, fontSize: 12),
            ),
            if (canBuy) ...[
              const SizedBox(height: 18),
              FilledButton.icon(
                key: const Key('v3-dashboard-no-plan-buy'),
                onPressed: () => controller.goToPage(AppPage.shop),
                style: FilledButton.styleFrom(
                  backgroundColor: p.lychee,
                  foregroundColor: p.onLychee,
                  minimumSize: const Size(156, 44),
                ),
                icon: const Icon(AppIcons.store, size: 18),
                label: Text(
                  v3Copy(context, zh: '选择套餐', en: 'Choose a plan', tw: '選擇方案'),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// A near-black local surface in dark mode; light mode keeps its own palette.
/// Do not replace the app canvas with the gray-green mockup background.
class _DashboardCard extends StatelessWidget {
  const _DashboardCard({
    required this.child,
    this.padding = const EdgeInsets.all(18),
  });
  final Widget child;
  final EdgeInsetsGeometry padding;

  @override
  Widget build(BuildContext context) =>
      V3WorkspaceCard(padding: padding, child: child);
}

const kConnectActionCardKey = Key('v3-connect-action-card');
const kCurrentNodeCardKey = Key('v3-current-node-card');
const kConnectOrbKey = Key('v3-connect-orb');


/// Desktop composition (blueprint §2.2): the dot map owns the stage; one
/// floating glass panel carries every live control — node, modes, the live
/// speed curve with the four metrics, and the plan summary.
class _DesktopWorkspace extends StatelessWidget {
  const _DesktopWorkspace({required this.controller});
  final AppController controller;

  /// The stage holds the map, orb and timer; the panel matches its height.
  static const double _stageHeight = 536;
  static const double _panelWidth = 320;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final status = controller.connectionStatus;
    final stage = V3WorkspaceCard(
      key: kConnectActionCardKey,
      padding: EdgeInsets.zero,
      child: ClipRRect(
        borderRadius: BorderRadius.circular(V3Layout.cardRadius),
        child: _ConnectIntroContent(
          controller: controller,
          status: status,
        ),
      ),
    );
    final panel = _GlassPanel(
              child: SingleChildScrollView(
                padding: const EdgeInsets.all(18),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    _NodeSection(controller: controller),
                    const SizedBox(height: 16),
                    Divider(color: p.line, height: 1),
                    const SizedBox(height: 16),
                    _ModeRail(controller: controller, flat: true),
                    const SizedBox(height: 16),
                    Divider(color: p.line, height: 1),
                    const SizedBox(height: 16),
                    _SessionMetrics(
                      controller: controller,
                      flat: true,
                      showCurve: true,
                    ),
                    const SizedBox(height: 16),
                    Divider(color: p.line, height: 1),
                    const SizedBox(height: 16),
                    _PlanSummary(controller: controller, flat: true),
                  ],
                ),
              ),
            );
    return LayoutBuilder(
      builder: (context, constraints) {
        // Narrow windows stack: the stage keeps the hero, the panel drops
        // under it at full width. Desktop at 900×700 uses the side-by-side
        // composition.
        if (constraints.maxWidth < 700) {
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              SizedBox(height: 320, child: stage),
              const SizedBox(height: 12),
              SizedBox(
                height: 520,
                child: panel,
              ),
            ],
          );
        }
        return SizedBox(
          height: _stageHeight,
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Expanded(child: stage),
              const SizedBox(width: 12),
              SizedBox(width: _panelWidth, child: panel),
            ],
          ),
        );
      },
    );
  }
}

/// The light glass surface (blueprint §1.4): a static blur behind a
/// translucent fill and a 1px highlight stroke. Desktop-only.
class _GlassPanel extends StatelessWidget {
  const _GlassPanel({required this.child});
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final radius = BorderRadius.circular(V3Radius.panel);
    return Container(
      decoration: BoxDecoration(borderRadius: radius, boxShadow: p.shadows),
      child: ClipRRect(
        borderRadius: radius,
        child: BackdropFilter(
          filter: ImageFilter.blur(sigmaX: 20, sigmaY: 20),
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: p.glass,
              borderRadius: radius,
              border: Border.all(color: p.glassBorder),
            ),
            child: child,
          ),
        ),
      ),
    );
  }
}

/// The panel's node section: identity, latency, tags and the switch entry.
class _NodeSection extends StatelessWidget {
  const _NodeSection({required this.controller});
  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final node = controller.currentNode;
    final displayName = controller.autoSelected
        ? node.name.isEmpty
              ? v3Copy(context, zh: '自动选择', en: 'Automatic', tw: '自動選擇')
              : node.name
        : node.name.isEmpty
        ? v3Copy(context, zh: '尚未选择节点', en: 'No node selected', tw: '尚未選擇節點')
        : node.name;
    return Column(
      key: kCurrentNodeCardKey,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Text(
              v3Copy(context, zh: '当前节点', en: 'Current node', tw: '目前節點'),
              style: TextStyle(
                color: p.ink,
                fontSize: 14,
                fontWeight: FontWeight.w800,
              ),
            ),
            const Spacer(),
            V3LatencyBadge(
              region: node.region,
              latency: node.latency,
              signal: true,
              statusSized: true,
            ),
          ],
        ),
        const SizedBox(height: 12),
        Row(
          children: [
            Container(
              width: 44,
              height: 44,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: p.surfaceRaised,
                borderRadius: BorderRadius.circular(V3Radius.field),
              ),
              child: V3NodeFlag(code: node.code, large: true),
            ),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Row(
                    children: [
                      Flexible(
                        child: Text(
                          displayName,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: p.ink,
                            fontSize: 15,
                            fontWeight: FontWeight.w800,
                          ),
                        ),
                      ),
                      if (controller.autoSelected && node.name.isNotEmpty) ...[
                        const SizedBox(width: 6),
                        Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 6,
                            vertical: 2,
                          ),
                          decoration: BoxDecoration(
                            color: p.lycheeSoft,
                            borderRadius: BorderRadius.circular(99),
                          ),
                          child: Text(
                            v3Copy(context, zh: '自动', en: 'Auto', tw: '自動'),
                            style: TextStyle(
                              color: p.lycheeInk,
                              fontSize: 10,
                              fontWeight: FontWeight.w800,
                            ),
                          ),
                        ),
                      ],
                    ],
                  ),
                  const SizedBox(height: 3),
                  Text(
                    node.englishName.isNotEmpty ? node.englishName : node.code,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                ],
              ),
            ),
          ],
        ),
        if (node.tags.isNotEmpty) ...[
          const SizedBox(height: 10),
          V3NodeTags(tags: node.tags, maxVisible: 2),
        ],
        const SizedBox(height: 12),
        SizedBox(
          width: double.infinity,
          height: 40,
          child: OutlinedButton.icon(
            onPressed: () => V3NodePicker.show(context),
            style: OutlinedButton.styleFrom(
              foregroundColor: p.ink,
              side: BorderSide(color: p.line),
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(V3Radius.field),
              ),
            ),
            icon: Icon(AppIcons.swap, size: 18, color: p.lychee),
            label: Text(
              v3Copy(context, zh: '切换节点', en: 'Change node', tw: '切換節點'),
            ),
          ),
        ),
      ],
    );
  }
}

/// The live throughput curve (blueprint §4): a 90-sample ring buffer fed by
/// the controller's speed notifiers — event-driven, no timers. Download
/// draws green with a soft area fill, upload draws aqua; the y-scale is
/// fixed at 14 MB/s so idle flatlines read as idle.
class _SpeedSparkline extends StatefulWidget {
  const _SpeedSparkline({required this.controller, required this.height});
  final AppController controller;
  final double height;

  @override
  State<_SpeedSparkline> createState() => _SpeedSparklineState();
}

class _SpeedSparklineState extends State<_SpeedSparkline> {
  static const int _kSamples = 90;
  final List<double> _down = <double>[];
  final List<double> _up = <double>[];
  bool _filled = false;

  @override
  void initState() {
    super.initState();
    _attach();
  }

  void _attach() {
    widget.controller.downBpsNotifier.addListener(_sample);
    widget.controller.upBpsNotifier.addListener(_sample);
  }

  void _detach() {
    widget.controller.downBpsNotifier.removeListener(_sample);
    widget.controller.upBpsNotifier.removeListener(_sample);
  }

  @override
  void didUpdateWidget(covariant _SpeedSparkline oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      oldWidget.controller.downBpsNotifier.removeListener(_sample);
      oldWidget.controller.upBpsNotifier.removeListener(_sample);
      _attach();
    }
  }

  @override
  void dispose() {
    _detach();
    super.dispose();
  }

  void _sample() {
    if (!mounted) return;
    _push();
    setState(() {});
  }

  void _push() {
    final down = widget.controller.downBpsNotifier.value / (1024 * 1024);
    final up = widget.controller.upBpsNotifier.value / (1024 * 1024);
    if (!_filled) {
      _down.addAll(List<double>.filled(_kSamples, down));
      _up.addAll(List<double>.filled(_kSamples, up));
      _filled = true;
      return;
    }
    _down.add(down);
    _up.add(up);
    if (_down.length > _kSamples) _down.removeAt(0);
    if (_up.length > _kSamples) _up.removeAt(0);
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    if (!_filled) _push();
    return RepaintBoundary(
      child: SizedBox(
        height: widget.height,
        width: double.infinity,
        child: CustomPaint(
          painter: _SparkPainter(
            down: List<double>.of(_down),
            up: List<double>.of(_up),
            palette: p,
          ),
        ),
      ),
    );
  }
}

class _SparkPainter extends CustomPainter {
  _SparkPainter({required this.down, required this.up, required this.palette});
  final List<double> down;
  final List<double> up;
  final V3Palette palette;

  static const double _maxMbps = 14;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.width <= 0 || size.height <= 0) return;
    final w = size.width;
    final h = size.height;
    double yOf(double mbps) =>
        h - 1 - (mbps.clamp(0, _maxMbps) / _maxMbps) * (h - 4);
    double xOf(int i) => down.length < 2 ? 0 : w * i / (down.length - 1);

    canvas.drawLine(
      Offset(0, h - 0.5),
      Offset(w, h - 0.5),
      Paint()
        ..color = palette.line
        ..strokeWidth = 1,
    );

    if (down.length > 1) {
      // Download: soft area under the line, then the line itself.
      final area = Path()..moveTo(0, h);
      for (var i = 0; i < down.length; i++) {
        area.lineTo(xOf(i), yOf(down[i]));
      }
      area
        ..lineTo(w, h)
        ..close();
      canvas.drawPath(
        area,
        Paint()
          ..shader = LinearGradient(
            begin: Alignment.topCenter,
            end: Alignment.bottomCenter,
            colors: [
              palette.success.withValues(alpha: 0.18),
              palette.success.withValues(alpha: 0),
            ],
          ).createShader(Rect.fromLTWH(0, 0, w, h)),
      );
      final downLine = Path()..moveTo(xOf(0), yOf(down[0]));
      for (var i = 1; i < down.length; i++) {
        downLine.lineTo(xOf(i), yOf(down[i]));
      }
      canvas.drawPath(
        downLine,
        Paint()
          ..color = palette.success
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2
          ..strokeCap = StrokeCap.round
          ..strokeJoin = StrokeJoin.round,
      );
    }

    if (up.length > 1) {
      final upLine = Path()..moveTo(xOf(0), yOf(up[0]));
      for (var i = 1; i < up.length; i++) {
        upLine.lineTo(xOf(i), yOf(up[i]));
      }
      canvas.drawPath(
        upLine,
        Paint()
          ..color = palette.aqua
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5
          ..strokeCap = StrokeCap.round
          ..strokeJoin = StrokeJoin.round,
      );
    }
  }

  @override
  bool shouldRepaint(_SparkPainter old) =>
      old.down.length != down.length ||
      old.up.length != up.length ||
      old.down.lastOrNull != down.lastOrNull ||
      old.up.lastOrNull != up.lastOrNull ||
      old.palette != palette;
}

class _ConnectIntroContent extends StatefulWidget {
  const _ConnectIntroContent({required this.controller, required this.status});
  final AppController controller;
  final ConnectionStatus status;

  @override
  State<_ConnectIntroContent> createState() => _ConnectIntroContentState();
}

class _ConnectIntroContentState extends State<_ConnectIntroContent> {
  /// A local core can flip busy→terminal in tens of milliseconds, which
  /// collapses the connect sequence into a snap. The amber state is the
  /// presentation: hold it on screen for at least this long so the eye reads
  /// tap → spinner → lime ripple as one motion. A handshake slower than the
  /// floor simply displays for its real duration.
  static const Duration _minBusyDisplay = Duration(milliseconds: 700);

  late ConnectionStatus _shown = widget.status;
  DateTime? _busySince;
  Timer? _release;

  static bool _isBusy(ConnectionStatus state) =>
      state == ConnectionStatus.connecting ||
      state == ConnectionStatus.disconnecting;

  @override
  void didUpdateWidget(covariant _ConnectIntroContent oldWidget) {
    super.didUpdateWidget(oldWidget);
    final target = widget.status;
    if (target == _shown) return;
    if (_isBusy(_shown) && !_isBusy(target)) {
      // Busy just ended: keep the amber frame until the floor elapses.
      final held = _busySince == null
          ? _minBusyDisplay
          : DateTime.now().difference(_busySince!);
      if (held < _minBusyDisplay) {
        final snapshot = target;
        _release?.cancel();
        _release = Timer(_minBusyDisplay - held, () {
          if (!mounted) return;
          setState(() {
            _shown = snapshot;
            _busySince = null;
            _release = null;
          });
        });
        return;
      }
      setState(() {
        _shown = target;
        _busySince = null;
      });
      return;
    }
    // Entering busy (or any idle hop, e.g. →error): show it immediately.
    if (_isBusy(target)) _busySince ??= DateTime.now();
    _release?.cancel();
    _release = null;
    setState(() => _shown = target);
  }

  @override
  void dispose() {
    _release?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final status = _shown;
    final connected = status == ConnectionStatus.connected;
    final connecting = _isBusy(status);
    // The corner badge speaks protection, not connection: red only while a
    // real fault exposes the tunnel, quiet gray for plain idle, lime once the
    // tunnel is up. The orb button below carries the live state.
    final protectionColor = _protectionColor(p, status);
    // The caption below the orb cross-fades on state changes; compute it once
    // so the AnimatedSwitcher key and the Text share one source.
    final caption = connected
        ? v3Copy(context, zh: '断开连接', en: 'Disconnect', tw: '中斷連線')
        : connecting
        ? v3Copy(context, zh: '处理中', en: 'Processing', tw: '處理中')
        : v3Copy(context, zh: '点击开始连接', en: 'Tap to connect', tw: '點擊開始連線');
    return Stack(
      children: [
        // The workspace card's background: the low-contrast dot-matrix world
        // map, the same painter the phone stage unfurls at page level. The
        // coastlines' card carries the ambience; the card structure above it
        // is untouched.
        const Positioned.fill(child: V3WorldMap()),
        Positioned.fill(
          child: Padding(
            padding: const EdgeInsets.all(V3Layout.cardPadding),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                // Node-card style: one badge in the top-right corner. The
                // orb button already shows the live state, so the label
                // speaks protection instead of echoing "connected" again.
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        v3Copy(
                          context,
                          zh: '连接状态',
                          en: 'Connection',
                          tw: '連線狀態',
                        ),
                        style: TextStyle(
                          color: p.ink,
                          fontSize: 14,
                          fontWeight: FontWeight.w800,
                        ),
                      ),
                    ),
                    AnimatedSwitcher(
                      duration: V3Motion.fast,
                      switchInCurve: V3Motion.ease,
                      switchOutCurve: V3Motion.ease.flipped,
                      transitionBuilder: (child, animation) =>
                          FadeTransition(opacity: animation, child: child),
                      child: V3StatusBadge(
                        key: ValueKey(status),
                        label: _protectionLabel(context, status),
                        color: protectionColor,
                        // A shield instead of a dot: filled while protected,
                        // hollow the moment protection drops.
                        icon: status == ConnectionStatus.connected
                            ? AppIcons.shield
                            : AppIcons.shield,
                      ),
                    ),
                  ],
                ),
                Expanded(
                  child: Center(
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        _ConnectionOrb(
                          controller: widget.controller,
                          status: status,
                        ),
                        const SizedBox(height: 9),
                        _ConnectionDuration(controller: widget.controller),
                        const SizedBox(height: 5),
                        AnimatedSwitcher(
                          duration: V3Motion.fast,
                          switchInCurve: Curves.easeOut,
                          switchOutCurve: Curves.easeIn,
                          transitionBuilder: (child, animation) =>
                              FadeTransition(
                                opacity: animation,
                                child: SlideTransition(
                                  position: Tween(
                                    begin: const Offset(0, 0.35),
                                    end: Offset.zero,
                                  ).animate(animation),
                                  child: child,
                                ),
                              ),
                          child: Text(
                            caption,
                            key: ValueKey(caption),
                            // The action hint is a footnote beneath the
                            // display-size session timer above it.
                            style: TextStyle(
                              color: p.inkMuted,
                              fontSize: 11,
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

/// Mobile: the dot map owns the top of the screen, one white sheet rises
/// over it and carries every live control in reading order — safety, routing,
/// live speed, the node and the single action. Desktop is untouched.
class _MobileConnectSection extends StatefulWidget {
  const _MobileConnectSection({required this.controller});
  final AppController controller;

  @override
  State<_MobileConnectSection> createState() => _MobileConnectSectionState();
}

class _MobileConnectSectionState extends State<_MobileConnectSection>
    with _ModeSwitching {
  @override
  Widget build(BuildContext context) {
    final controller = widget.controller;
    final p = V3Palette.of(context);
    final hasCarousel = controller.updateInfo != null;
    final viewport = MediaQuery.sizeOf(context);
    // The map stays a compact texture band (160–180dp): the connection card
    // below it is the actual first-screen content, so the hero must not eat
    // the thumb zone on tall phones.
    final heroHeight = (viewport.height * .32).clamp(160.0, 180.0);
    return Column(
      key: kConnectActionCardKey,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (hasCarousel)
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 6, 12, 0),
            child: V3NoticeCarousel(controller: controller),
          ),
        _MobileConnectStage(
          controller: controller,
          height: heroHeight,
          banner: hasCarousel || controller.notices.isEmpty
              ? null
              : V3HtmlPhoneNotice(controller: controller),
        ),
        // The sheet is painted 18dp higher than it is laid out, so the dot
        // field stays visible inside its rounded shoulders. It floats with
        // side margins like every other card: edge-to-edge sheets read as
        // unfinished on a phone that uses inset cards everywhere else.
        Transform.translate(
          offset: const Offset(0, -18),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(12, 0, 12, 12),
            child: Container(
              decoration: BoxDecoration(
                color: p.surface,
                borderRadius: BorderRadius.circular(28),
                // Floating language straight from the palette: the hairline
                // gives the edge its crispness on the near-white canvas,
                // the three-pass shadow does the lifting.
                border: Border.all(color: p.hairline),
                boxShadow: p.shadows,
              ),
              padding: const EdgeInsets.fromLTRB(14, 16, 14, 2),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                V3DashboardAlerts(controller: controller),
                _MobileSecurityCard(controller: controller),
                const SizedBox(height: 12),
                // Native routing mode values stay bound to the controller.
                _ModeSegment<ProxyMode>(
                  values: ProxyMode.values,
                  label: _modeTitle,
                  icons: _modeIcon,
                  selected: controller.proxyMode,
                  busy: _busy,
                  onSurface: true,
                  onSelect: (mode) =>
                      _runModeSwitch(() => _setProxyMode(mode)),
                  trackKey: 'v3-route-mode-track',
                ),
                const SizedBox(height: 12),
                _MobileSpeedTiles(controller: controller),
                const SizedBox(height: 12),
                _MobileNodeCard(controller: controller),
                const SizedBox(height: 14),
                _MobileConnectCapsule(
                  controller: controller,
                  status: controller.connectionStatus,
                ),
                const SizedBox(height: 10),
                Center(
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text(
                        v3Copy(context,
                            zh: '连接时长', en: 'Duration', tw: '連線時長'),
                        style: TextStyle(color: p.inkMuted, fontSize: 11),
                      ),
                      const SizedBox(width: 6),
                      _ConnectionDuration(
                        controller: controller,
                        fontSize: 12,
                      ),
                    ],
                  ),
                ),
                const SizedBox(height: 12),
                Divider(
                  height: 1,
                  thickness: 1,
                  color: p.line.withValues(alpha: .8),
                ),
                _MobileTodayUsageCard(controller: controller),
              ],
            ),
          ),
        ),
        ),
      ],
    );
  }
}

/// The map stage: dot field fading into the sheet, a glowing marker on the
/// active node's approximate position, and the notice strip floating on top.
class _MobileConnectStage extends StatelessWidget {
  const _MobileConnectStage({
    required this.controller,
    required this.height,
    this.banner,
  });
  final AppController controller;
  final double height;
  final Widget? banner;

  @override
  Widget build(BuildContext context) {
    final status = controller.connectionStatus;
    final connected = status == ConnectionStatus.connected;
    return SizedBox(
      height: height,
      child: Stack(
        children: [
          Positioned.fill(
            child: ShaderMask(
              blendMode: BlendMode.dstIn,
              shaderCallback: (rect) => const LinearGradient(
                begin: Alignment.topCenter,
                end: Alignment.bottomCenter,
                colors: [Colors.white, Colors.white, Color(0x00FFFFFF)],
                stops: [0, .88, 1],
              ).createShader(rect),
              child: Padding(
                // Top inset clears the floating notice strip only while one
                // is up; without it the field starts right under the status
                // bar instead of leaving a dead band.
                padding: EdgeInsets.fromLTRB(
                    2, banner != null ? 56 : 14, 2, 0),
                child: Stack(
                  fit: StackFit.expand,
                  children: [
                    const V3WorldMap(),
                    V3WorldMapNodePin(
                      countryCode: controller.currentNode.code,
                      connected: connected,
                      glow: true,
                    ),
                  ],
                ),
              ),
            ),
          ),
          if (banner != null)
            Positioned(left: 12, right: 12, top: 4, child: banner!),
        ],
      ),
    );
  }
}

/// The reference's safety block: a tinted card that names the state in the
/// clear — red while the traffic leaves the device unprotected, green once the
/// tunnel is up, amber while it is being moved.
class _MobileSecurityCard extends StatelessWidget {
  const _MobileSecurityCard({required this.controller});
  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final status = controller.connectionStatus;
    final connected = status == ConnectionStatus.connected;
    final busy = status == ConnectionStatus.connecting ||
        status == ConnectionStatus.disconnecting;
    final tone = connected
        ? p.success
        : busy
            ? p.warning
            : p.danger;
    final ink = connected
        ? p.successInk
        : busy
            ? p.warningInk
            : p.dangerInk;
    final detail = switch (status) {
      ConnectionStatus.connected => v3Copy(context,
          zh: '已连接 · 网络检测通过',
          en: 'Connected · checks passed',
          tw: '已連線 · 網路檢測通過'),
      ConnectionStatus.connecting => v3Copy(context,
          zh: '正在建立隧道', en: 'Opening the tunnel', tw: '正在建立通道'),
      ConnectionStatus.disconnecting => v3Copy(context,
          zh: '正在断开隧道', en: 'Closing the tunnel', tw: '正在中斷通道'),
      ConnectionStatus.error => v3Copy(context,
          zh: '连接失败 · 当前网络不安全',
          en: 'Failed · this network is exposed',
          tw: '連線失敗 · 目前網路不安全'),
      ConnectionStatus.disconnected => v3Copy(context,
          zh: '未连接 · 当前网络不安全',
          en: 'Not connected · this network is exposed',
          tw: '未連線 · 目前網路不安全'),
    };
    return Container(
      key: const ValueKey('v3-mobile-security-card'),
      padding: const EdgeInsets.fromLTRB(12, 10, 12, 10),
      decoration: BoxDecoration(
        color: tone.withValues(alpha: .10),
        borderRadius: BorderRadius.circular(16),
      ),
      child: Row(
        children: [
          Container(
            width: 38,
            height: 38,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: p.surface,
              borderRadius: BorderRadius.circular(12),
            ),
            child: Icon(
              connected ? AppIcons.shield : AppIcons.shieldOff,
              size: 19,
              color: tone,
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  v3Copy(context,
                      zh: '安全状态', en: 'Safety', tw: '安全狀態'),
                  style: TextStyle(
                    color: p.ink,
                    fontSize: 14,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  detail,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: ink,
                    fontSize: 12,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// The two directions side by side — live rate while connected, a plain
/// "not connected" while the tunnel is down.
class _MobileSpeedTiles extends StatelessWidget {
  const _MobileSpeedTiles({required this.controller});
  final AppController controller;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final connected =
        controller.connectionStatus == ConnectionStatus.connected;
    return Row(
      children: [
        Expanded(
          child: _MobileSpeedTile(
            label: v3Copy(context, zh: '上传', en: 'Upload', tw: '上傳'),
            icon: AppIcons.arrowUp,
            tone: p.aqua,
            ink: p.aquaInk,
            bps: controller.upBpsNotifier,
            connected: connected,
          ),
        ),
        const SizedBox(width: 10),
        Expanded(
          child: _MobileSpeedTile(
            label: v3Copy(context, zh: '下载', en: 'Download', tw: '下載'),
            icon: AppIcons.arrowDown,
            tone: p.success,
            ink: p.successInk,
            bps: controller.downBpsNotifier,
            connected: connected,
          ),
        ),
      ],
    );
  }
}

class _MobileSpeedTile extends StatelessWidget {
  const _MobileSpeedTile({
    required this.label,
    required this.icon,
    required this.tone,
    required this.ink,
    required this.bps,
    required this.connected,
  });

  final String label;
  final IconData icon;
  final Color tone;
  final Color ink;
  final ValueListenable<int> bps;
  final bool connected;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(10, 10, 10, 10),
      decoration: BoxDecoration(
        color: tone.withValues(alpha: .12),
        borderRadius: BorderRadius.circular(16),
      ),
      child: Row(
        children: [
          Container(
            width: 30,
            height: 30,
            alignment: Alignment.center,
            decoration: BoxDecoration(color: p.surface, shape: BoxShape.circle),
            child: Icon(icon, size: 15, color: tone),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  label,
                  style: TextStyle(
                    color: p.inkMuted,
                    fontSize: 11,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(height: 3),
                ValueListenableBuilder<int>(
                  valueListenable: bps,
                  builder: (context, value, _) => FittedBox(
                    fit: BoxFit.scaleDown,
                    alignment: Alignment.centerLeft,
                    child: Text(
                      connected
                          ? _speed(value)
                          : v3Copy(context,
                              zh: '未连接', en: 'Idle', tw: '未連線'),
                      maxLines: 1,
                      style: TextStyle(
                        color: connected ? ink : p.inkMuted,
                        fontSize: 13,
                        fontWeight: FontWeight.w700,
                        fontFeatures: const [FontFeature.tabularFigures()],
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// The node row: flag, name, latency and tags, one tap opens the nodes tab,
/// the bolt re-probes this node without leaving the connection page.
class _MobileNodeCard extends StatelessWidget {
  const _MobileNodeCard({required this.controller});
  final AppController controller;

  Future<void> _testLatency(BuildContext context) async {
    final controller = AppScope.read(context);
    if (controller.isLatencyTesting) return;
    final overlay = Overlay.of(context, rootOverlay: true);
    final failure = v3Copy(context,
        zh: '测速失败或节点超时',
        en: 'Test failed or node timed out',
        tw: '測速失敗或節點逾時');
    try {
      final ok = await controller.testLatencies(
        ids: {controller.currentNode.id},
      );
      if (!context.mounted) return;
      if (!ok) {
        V3Toast.showInOverlay(overlay, failure, type: V3ToastType.warning);
      }
    } catch (_) {
      if (context.mounted) {
        V3Toast.showInOverlay(overlay, failure, type: V3ToastType.warning);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final node = controller.currentNode;
    final displayName = controller.autoSelected
        ? node.name.isEmpty
            ? v3Copy(context, zh: '自动选择', en: 'Automatic', tw: '自動選擇')
            : node.name
        : node.name.isEmpty
            ? v3Copy(context,
                zh: '尚未选择节点', en: 'No node selected', tw: '尚未選擇節點')
            : node.name;
    return Container(
      decoration: BoxDecoration(
        color: V3MobileDesign.card(context),
        borderRadius: BorderRadius.circular(16),
        border: Border.all(color: p.line),
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(16),
        child: V3Pressable(
          key: kCurrentNodeCardKey,
          onTap: () => controller.goToPage(AppPage.nodes),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(12, 12, 6, 12),
            child: Row(
              children: [
                Container(
                  width: 42,
                  height: 42,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: p.surfaceRaised,
                    shape: BoxShape.circle,
                  ),
                  child: V3NodeFlag(code: node.code),
                ),
                const SizedBox(width: 11),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Row(
                        children: [
                          Flexible(
                            child: Text(
                              displayName,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                color: p.ink,
                                fontSize: 15,
                                fontWeight: FontWeight.w600,
                              ),
                            ),
                          ),
                          if (controller.autoSelected &&
                              node.name.isNotEmpty) ...[
                            const SizedBox(width: 6),
                            Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 6,
                                vertical: 2,
                              ),
                              decoration: BoxDecoration(
                                color: p.lycheeSoft,
                                borderRadius: BorderRadius.circular(99),
                              ),
                              child: Text(
                                v3Copy(context,
                                    zh: '自动', en: 'Auto', tw: '自動'),
                                style: TextStyle(
                                  color: p.lycheeInk,
                                  fontSize: 10,
                                  fontWeight: FontWeight.w800,
                                ),
                              ),
                            ),
                          ],
                        ],
                      ),
                      const SizedBox(height: 5),
                      Row(
                        children: [
                          V3LatencyBadge(
                            region: node.region,
                            latency: node.latency,
                          ),
                          if (node.tags.isNotEmpty) ...[
                            const SizedBox(width: 8),
                            Flexible(
                              child: V3NodeTags(
                                tags: node.tags, maxVisible: 2,
                                chipMaxWidth: 60, showOverflow: false),
                            ),
                          ],
                        ],
                      ),
                    ],
                  ),
                ),
                Icon(AppIcons.chevronRight, size: 18, color: p.inkMuted),
                V3Pressable(
                  onTap: controller.isLatencyTesting
                      ? null
                      : () => _testLatency(context),
                  child: Padding(
                    padding: const EdgeInsets.all(8),
                    child: Icon(
                      AppIcons.zap,
                      size: 16,
                      color: p.inkMuted,
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The single action. The fill is the state: coral while the traffic is
/// exposed, green once the tunnel is up. The spoken label stays the action
/// ("立即连接" / "断开连接") so a screen reader still says what a tap does.
class _MobileConnectCapsule extends StatelessWidget {
  const _MobileConnectCapsule({
    required this.controller,
    required this.status,
  });

  final AppController controller;
  final ConnectionStatus status;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final busy = status == ConnectionStatus.connecting ||
        status == ConnectionStatus.disconnecting;
    final connected = status == ConnectionStatus.connected;
    final locked = controller.connectionActionLocked;
    final dark = Theme.of(context).brightness == Brightness.dark;
    final tone = connected ? p.success : p.lychee;
    final foreground = busy ? p.ink : (dark ? p.onLychee : Colors.white);
    final duration = v3ReducedMotion(context) ? Duration.zero : V3Motion.fast;
    final spoken = connected
        ? v3Copy(context, zh: '断开连接', en: 'Disconnect', tw: '中斷連線')
        : v3Copy(context, zh: '立即连接', en: 'Connect', tw: '立即連線');
    final visible = busy
        ? v3Copy(context, zh: '连接处理中', en: 'Processing', tw: '連線處理中')
        : connected
            ? v3Copy(context, zh: '已连接', en: 'Connected', tw: '已連線')
            : v3Copy(context, zh: '未连接', en: 'Not connected', tw: '未連線');

    Future<void> runToggle() async {
      final error = await controller.toggleConnection();
      if (error == null &&
          context.mounted &&
          controller.connectionStatus == ConnectionStatus.connected) {
        V3Toast.show(context, v3Copy(context,
            zh: '连接成功', en: 'Connected', tw: '連線成功'),
            type: V3ToastType.success);
      }
    }

    return Semantics(
      key: kConnectOrbKey,
      container: true,
      button: true,
      enabled: !locked,
      label: spoken,
      onTap: locked ? null : runToggle,
      child: ExcludeSemantics(
        child: AnimatedContainer(
          duration: duration,
          curve: V3Motion.ease,
          width: double.infinity,
          constraints: const BoxConstraints(minHeight: 54),
          decoration: BoxDecoration(
            gradient: busy
                ? null
                : LinearGradient(
                    begin: Alignment.topCenter,
                    end: Alignment.bottomCenter,
                    colors: [
                      Color.lerp(tone, Colors.white, .18)!,
                      tone,
                    ],
                  ),
            color: busy ? p.surfaceRaised : null,
            borderRadius: BorderRadius.circular(27),
            // Only the busy state draws an outline: a transparent border
            // would still inset the gradient by a pixel.
            border: busy ? Border.all(color: p.line) : null,
            boxShadow: busy
                ? null
                : [
                    BoxShadow(
                      color: tone.withValues(alpha: dark ? .28 : .32),
                      blurRadius: 18,
                      offset: const Offset(0, 8),
                    ),
                  ],
          ),
          child: Material(
            color: Colors.transparent,
            child: InkWell(
              key: const ValueKey('v3-mobile-connect-pill'),
              onTap: locked ? null : runToggle,
              borderRadius: BorderRadius.circular(27),
              child: Padding(
                padding:
                    const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                child: Center(
                  child: AnimatedSwitcher(
                    duration: duration,
                    child: busy
                        ? SizedBox(
                            key: const ValueKey('v3-mobile-connect-loading'),
                            width: 20,
                            height: 20,
                            child: CircularProgressIndicator(
                              strokeWidth: 2,
                              color: p.warningInk,
                            ),
                          )
                        : Row(
                            key: ValueKey(
                                'v3-mobile-connect-${connected ? 'on' : 'off'}'),
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Icon(
                                connected ? AppIcons.check : AppIcons.power,
                                size: 18,
                                color: foreground,
                              ),
                              const SizedBox(width: 8),
                              Flexible(
                                child: Text(
                                  visible,
                                  textAlign: TextAlign.center,
                                  style: TextStyle(
                                    color: foreground,
                                    fontSize: 16,
                                    fontWeight: FontWeight.w700,
                                  ),
                                ),
                              ),
                            ],
                          ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Two quiet plan metrics under the action: real data, never inferred from
/// the subscription's total quota.
class _MobileTodayUsageCard extends StatelessWidget {
  const _MobileTodayUsageCard({required this.controller});

  final AppController controller;

  static String _formatGb(double value) => value < 1
      ? '${(value * 1024).toStringAsFixed(0)} MB'
      : '${value.toStringAsFixed(2)} GB';

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final hasDailyData = controller.trafficUsage.isNotEmpty;
    final today = hasDailyData ? _formatGb(controller.todayTrafficGb) : '—';
    final remaining = controller.isInitialLoading &&
            controller.traffic.totalGb <= 0
        ? '—'
        : '${controller.traffic.remainGb.toStringAsFixed(1)} GB';
    return Padding(
      key: const ValueKey('v3-mobile-daily-usage'),
      padding: const EdgeInsets.fromLTRB(2, 12, 2, 12),
      child: Row(
        children: [
          Expanded(
            child: _MobileUsageStat(
              label: v3Copy(context,
                  zh: '今日已用', en: 'Used today', tw: '今日已用'),
              value: today,
            ),
          ),
          Container(width: 1, height: 26, color: p.line.withValues(alpha: .8)),
          const SizedBox(width: 18),
          Expanded(
            child: _MobileUsageStat(
              label: v3Copy(context,
                  zh: '剩余流量', en: 'Remaining', tw: '剩餘流量'),
              value: remaining,
            ),
          ),
        ],
      ),
    );
  }
}

class _MobileUsageStat extends StatelessWidget {
  const _MobileUsageStat({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(label, style: TextStyle(color: p.inkMuted, fontSize: 11)),
        const SizedBox(height: 4),
        FittedBox(
          fit: BoxFit.scaleDown,
          alignment: Alignment.centerLeft,
          child: Text(
            value,
            maxLines: 1,
            style: TextStyle(
              color: p.ink,
              fontSize: 15,
              fontWeight: FontWeight.w700,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
        ),
      ],
    );
  }
}

/// The connect action: fill, icon and halo transition with the connection
/// state machine instead of snapping. One-shots (success ripple, error shake)
/// fire only on live transitions — never on mount, so an error-banner mount
/// stays still.
class _ConnectionOrb extends StatefulWidget {
  const _ConnectionOrb({
    required this.controller,
    required this.status,
  });
  final AppController controller;
  final ConnectionStatus status;

  @override
  State<_ConnectionOrb> createState() => _ConnectionOrbState();
}

class _ConnectionOrbState extends State<_ConnectionOrb>
    with TickerProviderStateMixin {
  static bool _isBusy(ConnectionStatus state) =>
      state == ConnectionStatus.connecting ||
      state == ConnectionStatus.disconnecting;

  // Breathe loop: only ticks while a connect/disconnect is in flight, so the
  // resting orb carries zero active tickers.
  late final AnimationController _pulse = AnimationController(
    vsync: this,
    // Bespoke 1400ms: a resting ambience breath, slower than any V3Motion
    // token so it reads as the orb being alive, never as a transition.
    duration: const Duration(milliseconds: 1400),
  );
  late final Animation<double> _breathe = CurvedAnimation(
    parent: _pulse,
    curve: Curves.easeInOut,
  );
  // One-shot success ripple (busy → connected).
  late final AnimationController _ripple = AnimationController(
    vsync: this,
    // Bespoke 450ms: a one-shot celebration bloom between fast and slow —
    // long enough to read, short enough not to lag the state swap.
    duration: const Duration(milliseconds: 450),
  );
  late final Animation<double> _rippleEase = CurvedAnimation(
    parent: _ripple,
    curve: Curves.easeOutCubic,
  );
  // One-shot error shake.
  late final AnimationController _shake = AnimationController(
    vsync: this,
    duration: V3Motion.medium,
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    // Mounted mid-connect (silent start): join the breathe loop, but never
    // fire one-shots on mount. Reduced motion keeps the orb static — it still
    // swaps spinner/icon and color, just without the pulsing halo.
    if (!v3ReducedMotion(context) &&
        _isBusy(widget.status) &&
        !_pulse.isAnimating) {
      _pulse.repeat(reverse: true);
    }
  }

  @override
  void didUpdateWidget(covariant _ConnectionOrb oldWidget) {
    super.didUpdateWidget(oldWidget);
    // Every AppScope notifyListeners rebuilds this subtree; only a real
    // status transition may touch the controllers.
    if (oldWidget.status == widget.status) return;
    final wasBusy = _isBusy(oldWidget.status);
    final isBusy = _isBusy(widget.status);
    final reduced = v3ReducedMotion(context);
    if (isBusy && !wasBusy) {
      if (!reduced) _pulse.repeat(reverse: true);
    } else if (!isBusy && wasBusy) {
      _pulse
        ..stop()
        ..value = 0;
    }
    if (reduced) return;
    if (widget.status == ConnectionStatus.connected) _ripple.forward(from: 0);
    if (widget.status == ConnectionStatus.error) _shake.forward(from: 0);
  }

  @override
  void dispose() {
    _pulse.dispose();
    _ripple.dispose();
    _shake.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final controller = widget.controller;
    final status = widget.status;
    // This control is desktop-only; the phone uses a full-width pill.
    const size = 86.0;
    final locked = controller.connectionActionLocked;
    final busy = _isBusy(status);
    final connected = status == ConnectionStatus.connected;
    // The new orb semantics: connected is success green (the old citrus fill
    // predates the palette's green-for-confirmed rule), busy stays amber,
    // error red, disconnected the lychee coral.
    final orbColor = switch (status) {
      ConnectionStatus.connected => p.success,
      ConnectionStatus.connecting ||
      ConnectionStatus.disconnecting => p.warning,
      ConnectionStatus.error => p.danger,
      ConnectionStatus.disconnected => p.lychee,
    };
    final label = busy
        ? v3Copy(context, zh: '正在切换连接', en: 'Changing connection', tw: '正在切換連線')
        : connected
        ? v3Copy(context, zh: '断开连接', en: 'Disconnect', tw: '中斷連線')
        : v3Copy(context, zh: '连接', en: 'Connect', tw: '連線');
    // The orb is the page's primary control: assistive tech must fire exactly
    // what a tap fires. ExcludeSemantics below prunes the InkWell's own
    // semantics, so the tap action has to live on this outer node.
    Future<void> runToggle() async {
      // Failure remains a persistent alert with a retry action.
      final error = await controller.toggleConnection();
      if (error == null &&
          context.mounted &&
          controller.connectionStatus == ConnectionStatus.connected) {
        V3Toast.show(
          context,
          v3Copy(
            context,
            zh: '连接成功',
            en: 'Connected',
            tw: '連線成功',
          ),
          type: V3ToastType.success,
        );
      }
    }

    return Semantics(
      key: kConnectOrbKey,
      container: true,
      button: true,
      enabled: !locked,
      label: label,
      onTap: locked ? null : runToggle,
      child: ExcludeSemantics(
        child: SizedBox(
          width: size,
          height: size,
          child: Stack(
            clipBehavior: Clip.none,
            alignment: Alignment.center,
            children: [
              // FX layer rides outside the tap target's bounds without taking
              // layout space: halo while busy, success ripple on connect. The
              // box stays 42dp larger than the orb on either side of any size.
              Positioned(
                left: -21,
                top: -21,
                width: size + 42,
                height: size + 42,
                child: IgnorePointer(
                  child: RepaintBoundary(
                    child: AnimatedBuilder(
                      animation: Listenable.merge([_pulse, _ripple]),
                      builder: (context, _) => CustomPaint(
                        painter: _OrbFxPainter(
                          breathe: _breathe.value,
                          haloActive: _pulse.isAnimating,
                          ripple: _rippleEase.value,
                          rippleActive:
                              _ripple.isAnimating || _ripple.value < 1.0,
                          haloColor: p.warning,
                          rippleColor: p.success,
                          orbRadius: size / 2,
                        ),
                      ),
                    ),
                  ),
                ),
              ),
              AnimatedBuilder(
                animation: _shake,
                builder: (context, child) {
                  final t = _shake.value;
                  return Transform.translate(
                    offset: Offset(math.sin(t * math.pi * 3) * 4 * (1 - t), 0),
                    child: child,
                  );
                },
                child: TweenAnimationBuilder<Color?>(
                  tween: ColorTween(end: orbColor),
                  duration: V3Motion.fast,
                  curve: Curves.easeOut,
                  builder: (context, color, _) => SizedBox(
                    width: size,
                    height: size,
                    child: Material(
                      color: color!,
                      shape: const CircleBorder(),
                      child: InkWell(
                        customBorder: const CircleBorder(),
                        onTap: locked ? null : runToggle,
                        child: Center(
                          child: AnimatedSwitcher(
                            duration: V3Motion.fast,
                            switchInCurve: V3Motion.ease,
                            switchOutCurve: V3Motion.ease.flipped,
                            transitionBuilder: (child, animation) =>
                                FadeTransition(
                                  opacity: animation,
                                  child: ScaleTransition(
                                    scale: Tween(
                                      begin: 0.85,
                                      end: 1.0,
                                    ).animate(animation),
                                    child: child,
                                  ),
                                ),
                            child: busy
                                ? SizedBox(
                                    key: const ValueKey('orb-spinner'),
                                    width: 24,
                                    height: 24,
                                    child: CircularProgressIndicator(
                                      strokeWidth: 2,
                                      color: p.onLychee,
                                    ),
                                  )
                                : Icon(
                                    connected
                                        ? AppIcons.stop
                                        : AppIcons.power,
                                    key: ValueKey(
                                      connected ? 'orb-stop' : 'orb-power',
                                    ),
                                    color: connected ? p.night : p.onLychee,
                                    size: 30,
                                  ),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Halo + ripple FX for the connect orb. Colors are resolved in build and
/// passed in, so dark mode is just another fill tween. `breathe`/`ripple`
/// are raw controller values; the painter stays silent when both are idle.
class _OrbFxPainter extends CustomPainter {
  const _OrbFxPainter({
    required this.breathe,
    required this.haloActive,
    required this.ripple,
    required this.rippleActive,
    required this.haloColor,
    required this.rippleColor,
    required this.orbRadius,
  });
  final double breathe;
  final bool haloActive;
  final double ripple;
  final bool rippleActive;
  final Color haloColor;
  final Color rippleColor;

  /// The orb's radius. The halo rides 2dp outside the rim and the ripple
  /// starts on the rim, so both scale with the phone stage's enlarged 96 orb.
  final double orbRadius;

  @override
  void paint(Canvas canvas, Size size) {
    final center = Offset(size.width / 2, size.height / 2);
    if (haloActive) {
      // Radius grows while the ring fades: a slow exhale, not a bounce.
      final halo = Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.6
        ..color = haloColor.withValues(alpha: 0.10 + 0.28 * (1 - breathe));
      canvas.drawCircle(center, orbRadius + 2 + 8 * breathe, halo);
    }
    if (rippleActive && ripple > 0.0) {
      final ring = Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3 * (1 - ripple) + 0.5
        ..color = rippleColor.withValues(alpha: 0.5 * (1 - ripple));
      canvas.drawCircle(center, orbRadius + 18 * ripple, ring);
    }
  }

  @override
  bool shouldRepaint(_OrbFxPainter oldDelegate) =>
      oldDelegate.breathe != breathe ||
      oldDelegate.ripple != ripple ||
      oldDelegate.haloActive != haloActive ||
      oldDelegate.rippleActive != rippleActive ||
      oldDelegate.haloColor != haloColor ||
      oldDelegate.rippleColor != rippleColor ||
      oldDelegate.orbRadius != orbRadius;
}

// Tick only the elapsed-time label, not the whole dashboard.
class _ConnectionDuration extends StatefulWidget {
  const _ConnectionDuration({required this.controller, this.fontSize = 28});
  final AppController controller;
  final double fontSize;

  @override
  State<_ConnectionDuration> createState() => _ConnectionDurationState();
}

class _ConnectionDurationState extends State<_ConnectionDuration> {
  Timer? _ticker;

  @override
  void initState() {
    super.initState();
    _syncTicker();
  }

  @override
  void didUpdateWidget(covariant _ConnectionDuration oldWidget) {
    super.didUpdateWidget(oldWidget);
    _syncTicker();
  }

  void _syncTicker() {
    if (widget.controller.connectionStatus == ConnectionStatus.connected) {
      _ticker ??= Timer.periodic(const Duration(seconds: 1), (_) {
        if (mounted) setState(() {});
      });
    } else {
      _ticker?.cancel();
      _ticker = null;
    }
  }

  @override
  void dispose() {
    _ticker?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // Display-level session timer: the single live number on the dashboard
    // gets the largest type in the workspace (M3 display role / HIG large
    // title). Tabular figures keep per-second digit swaps from shifting
    // glyphs; muted gray while idle reads as "not started".
    final connected =
        widget.controller.connectionStatus == ConnectionStatus.connected;
    return Text(
      _duration(widget.controller.connectedDuration),
      key: const Key('v3-connection-duration'),
      style: TextStyle(
        color: connected ? p.ink : p.inkMuted,
        fontSize: widget.fontSize,
        height: 1.0,
        fontWeight: FontWeight.w700,
        fontFeatures: const [FontFeature.tabularFigures()],
      ),
    );
  }
}

/// Hide unsupported system-proxy status from Android and Linux Home.
bool v3ShowsNetworkMode(TargetPlatform platform, NetworkMode mode) =>
    mode == NetworkMode.tun ||
    platform == TargetPlatform.windows ||
    platform == TargetPlatform.macOS;

/// Phones merge connection, node and routing into one card; desktop keeps
/// the three-surface workspace.
bool v3UsesMergedConnectionCard(TargetPlatform platform) =>
    platform == TargetPlatform.android || platform == TargetPlatform.iOS;

class _ModeRail extends StatefulWidget {
  const _ModeRail({required this.controller, this.flat = false});
  final AppController controller;

  /// When true the rail renders bare (the glass panel supplies the surface).
  final bool flat;

  @override
  State<_ModeRail> createState() => _ModeRailState();
}

/// Both mode switchers reload the core config on switch; a second tap while
/// the first is still applying would race it. The busy lock and the two
/// switch actions live here so the desktop rail and the phone's merged card
/// share one contract.
mixin _ModeSwitching<T extends StatefulWidget> on State<T> {
  bool _busy = false;

  Future<void> _runModeSwitch(Future<void> Function() action) async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await action();
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  AppController get _modeController => (widget as dynamic).controller;

  Future<void> _setNetworkMode(NetworkMode mode) async {
    final controller = _modeController;
    final error = await controller.setNetworkMode(mode);
    if (!mounted) return;
    if (error != null) {
      V3Toast.show(context, error, type: V3ToastType.error);
      return;
    }
    final label = _networkModeLabel(context, mode);
    final applied = controller.coreProcessRunning
        ? v3Copy(
            context,
            zh: '已切换到$label，重连后生效',
            en: 'Switched mode; reconnect to apply it',
            tw: '已切換至$label，重新連線後生效',
          )
        : v3Copy(
            context,
            zh: '连接模式已切换，将在下次连接时生效',
            en: 'Mode switched. It applies on your next connection.',
            tw: '連線模式已切換，將於下次連線時生效',
          );
    V3Toast.show(context, applied, type: V3ToastType.success);
  }

  Future<void> _setProxyMode(ProxyMode mode) async {
    final error = await _modeController.setProxyMode(mode);
    if (!mounted) return;
    if (error != null) {
      V3Toast.show(context, error, type: V3ToastType.error);
      return;
    }
    V3Toast.show(
      context,
      v3Copy(
        context,
        zh: '已切换到${_modeTitle(context, mode)}',
        en: 'Switched to ${_modeTitle(context, mode)}',
        tw: '已切換至${_modeTitle(context, mode)}',
      ),
      type: V3ToastType.success,
    );
  }
}

class _ModeRailState extends State<_ModeRail> with _ModeSwitching {
  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final controller = widget.controller;
    final networkModes = NetworkMode.values
        .where((mode) => v3ShowsNetworkMode(defaultTargetPlatform, mode))
        .toList();
    // Android's VPN stack is always tunnelled and Linux has no system-proxy
    // setter: a selector with a single option would read as a broken choice,
    // so the whole network-mode group disappears there and only routing shows.
    final Widget? network = networkModes.length > 1
        ? Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                v3Copy(context, zh: '代理模式', en: 'Network mode', tw: '代理模式'),
                style: TextStyle(
                  color: p.ink,
                  fontSize: 12,
                  fontWeight: FontWeight.w800,
                ),
              ),
              const SizedBox(height: 8),
              _ModeSegment<NetworkMode>(
                values: networkModes,
                label: _networkModeLabel,
                selected: controller.networkMode,
                busy: _busy,
                onSelect: (mode) => _runModeSwitch(() => _setNetworkMode(mode)),
                trackKey: 'v3-network-mode-track',
                optionKey: (mode) => 'v3-network-mode-${mode.storageKey}',
              ),
            ],
          )
        : null;
    final routing = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          v3Copy(context, zh: '路由模式', en: 'Routing mode', tw: '路由模式'),
          style: TextStyle(
            color: p.ink,
            fontSize: 12,
            fontWeight: FontWeight.w800,
          ),
        ),
        const SizedBox(height: 8),
        _ModeSegment<ProxyMode>(
          values: ProxyMode.values,
          label: _modeTitle,
          selected: controller.proxyMode,
          busy: _busy,
          onSelect: (mode) => _runModeSwitch(() => _setProxyMode(mode)),
          trackKey: 'v3-route-mode-track',
        ),
      ],
    );
    final content = LayoutBuilder(
        builder: (context, constraints) {
          if (network == null) return routing;
          if (constraints.maxWidth < 555) {
            return Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [network, const SizedBox(height: 14), routing],
            );
          }
          return Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(child: network),
              const SizedBox(width: 14),
              SizedBox(
                height: 69,
                child: VerticalDivider(color: p.line, width: 1),
              ),
              const SizedBox(width: 14),
              Expanded(child: routing),
            ],
          );
        },
      );
    return widget.flat
        ? content
        : _DashboardCard(
            padding: const EdgeInsets.all(V3Layout.cardPadding),
            child: content,
          );
  }
}

/// A continuous segmented capsule: one raised track holding every option,
/// the current selection a neutral surface thumb that slides between options,
/// the one segmented language shared with V3MobileSegmented. Both
/// dashboard mode groups render through this widget so the 2-option and
/// 3-option groups read as one control family.
class _ModeSegment<T> extends StatelessWidget {
  const _ModeSegment({
    required this.values,
    required this.label,
    required this.selected,
    required this.busy,
    required this.onSelect,
    this.trackKey,
    this.optionKey,
    this.icons,
    this.onSurface = false,
  });
  final List<T> values;
  final String Function(BuildContext, T) label;
  final T selected;
  final bool busy;
  final ValueChanged<T> onSelect;
  final String? trackKey;
  final String Function(T)? optionKey;

  /// Optional glyph per option — the phone's routing control labels each mode
  /// with a shape as well as a word, so it reads at a glance.
  final IconData Function(T)? icons;

  /// Draws the track as a white, hairline-outlined well instead of the raised
  /// gray one: the phone sheet is already white, so the control has to be
  /// built from outline rather than tone.
  final bool onSurface;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    return Container(
      key: trackKey == null ? null : ValueKey<String>(trackKey!),
      width: double.infinity,
      padding: const EdgeInsets.all(4),
      decoration: BoxDecoration(
        color: onSurface ? p.surface : p.surfaceRaised,
        borderRadius: BorderRadius.circular(V3Radius.field),
        border: onSurface ? Border.all(color: p.line) : null,
      ),
      child: Stack(
        children: [
          // The selection is a soft pill that slides between options — the
          // same lycheeSoft fill + lychee ring the node rows and chips select
          // with, so every V3 selection speaks one language. Aligning a 1/n
          // thumb on the [-1..1] axis gives iOS-style travel with no pixel
          // math, and the pill starts at the current selection so mounts
          // never animate.
          Positioned.fill(
            child: IgnorePointer(
              child: AnimatedAlign(
                duration: V3Motion.fast,
                curve: V3Motion.ease,
                alignment: Alignment(
                  values.length < 2
                      ? 0
                      : -1 + 2 * values.indexOf(selected) / (values.length - 1),
                  0,
                ),
                child: FractionallySizedBox(
                  widthFactor: 1 / values.length,
                  // DecoratedBox alone has no child and would collapse to
                  // zero under the loose align constraints — expand first so
                  // the pill actually fills its fraction of the track.
                  child: SizedBox.expand(
                    child: DecoratedBox(
                      decoration: BoxDecoration(
                        color: p.surface,
                        border: Border.all(
                          color: onSurface ? p.line : p.hairline,
                        ),
                        borderRadius: BorderRadius.circular(V3Radius.control),
                        boxShadow: [
                          BoxShadow(
                            color: p.ink.withValues(alpha: onSurface ? .09 : .06),
                            offset: const Offset(0, 1),
                            blurRadius: 4,
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
          Row(
            children: [
              for (final value in values)
                Expanded(
                  // Assistive tech: each option is its own button node with a
                  // selected flag inside a mutually exclusive group - the
                  // same contract SegmentedButton/NavigationDestination
                  // publish. V3Pressable rides above the thumb so the press
                  // ink lands on the option surface instead of on a Material
                  // beneath the card fill. The padding lives inside it so
                  // the ink still covers the full option rect.
                  child: Semantics(
                    container: true,
                    button: true,
                    selected: value == selected,
                    inMutuallyExclusiveGroup: true,
                    onTap: busy || value == selected
                        ? null
                        : () => onSelect(value),
                    child: V3Pressable(
                      key: optionKey == null
                          ? null
                          : ValueKey<String>(optionKey!(value)),
                      onTap: busy || value == selected
                          ? null
                          : () => onSelect(value),
                      borderRadius: BorderRadius.circular(V3Radius.control),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(vertical: 13),
                        child: SizedBox(
                          width: double.infinity,
                          // The ink swap animates with the travelling pill; a
                          // bare TextStyle color would snap while the pill glides.
                          child: TweenAnimationBuilder<Color?>(
                            tween: ColorTween(
                              end: value == selected ? p.ink : p.inkMuted,
                            ),
                            duration: V3Motion.fast,
                            curve: V3Motion.ease,
                            builder: (context, color, _) => Row(
                              mainAxisAlignment: MainAxisAlignment.center,
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                if (icons != null) ...[
                                  Icon(
                                    icons!(value),
                                    size: 14,
                                    color: color,
                                  ),
                                  const SizedBox(width: 5),
                                ],
                                Flexible(
                                  child: Text(
                                    label(context, value),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    textAlign: TextAlign.center,
                                    style: TextStyle(
                                      color: color,
                                      fontSize: 12,
                                      fontWeight: selected == value
                                          ? FontWeight.w800
                                          : FontWeight.w700,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }
}

/// The session card: four gauges in one row on desktop, a 2x2 grid on
/// phones. The reachability strip is appended on desktop only — a phone's
/// slots are far too narrow for four sites.
class _SessionMetrics extends StatelessWidget {
  const _SessionMetrics({
    required this.controller,
    this.flat = false,
    this.showCurve = false,
  });
  final AppController controller;

  /// Bare mode for the glass panel; [showCurve] adds the live sparkline.
  final bool flat;
  final bool showCurve;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final content = Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (showCurve) ...[
            _SpeedSparkline(controller: controller, height: 64),
            const SizedBox(height: 14),
          ],
          LayoutBuilder(
            builder: (context, constraints) {
              final compact = constraints.maxWidth < 450;
              // Traffic arrives through ValueNotifiers, not AppController.notifyListeners.
              // Subscribe here so the displayed B/s changes without a page rebuild.
              final download = ValueListenableBuilder<int>(
                valueListenable: controller.downBpsNotifier,
                builder: (context, bps, _) => _Metric(
                  label: v3Copy(
                    context,
                    zh: '下载速度',
                    en: 'Download speed',
                    tw: '下載速度',
                  ),
                  value: _speed(bps),
                  icon: AppIcons.arrowDown,
                  color: p.successInk,
                ),
              );
              final upload = ValueListenableBuilder<int>(
                valueListenable: controller.upBpsNotifier,
                builder: (context, bps, _) => _Metric(
                  label: v3Copy(
                    context,
                    zh: '上传速度',
                    en: 'Upload speed',
                    tw: '上傳速度',
                  ),
                  value: _speed(bps),
                  icon: AppIcons.arrowUp,
                  color: p.lycheeInk,
                ),
              );
              final session = ValueListenableBuilder<int>(
                valueListenable: controller.sessionBytesNotifier,
                builder: (context, bytes, _) => _Metric(
                  label: v3Copy(
                    context,
                    zh: '本次流量',
                    en: 'This session',
                    tw: '本次流量',
                  ),
                  value: _bytes(bytes),
                  icon: AppIcons.gauge,
                  color: p.warningInk,
                ),
              );
              final connections = ValueListenableBuilder<int>(
                valueListenable: controller.connectionsCountNotifier,
                builder: (context, count, _) => _Metric(
                  label: v3Copy(
                    context,
                    zh: '活动连接',
                    en: 'Connections',
                    tw: '活動連線',
                  ),
                  value: '$count',
                  icon: AppIcons.link,
                  color: p.aquaInk,
                ),
              );
              // One shared cell inset keeps the columns on the same grid:
              // every label starts at the same offset from its divider.
              Widget cell(Widget metric) => Expanded(
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  child: metric,
                ),
              );
              Widget divider() =>
                  Container(width: 1, height: 38, color: p.line);
              final gauge = compact
                  ? Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Row(children: [cell(session), cell(connections)]),
                        const SizedBox(height: 12),
                        Row(children: [cell(download), cell(upload)]),
                      ],
                    )
                  : Row(
                      children: [
                        cell(session),
                        divider(),
                        cell(connections),
                        divider(),
                        cell(download),
                        divider(),
                        cell(upload),
                      ],
                    );
              // The gauges are the card's whole content: the four-site
              // reachability strip is gone — it read a server-side story the
              // app can't act on, and the gauges already carry the live truth.
              return gauge;
            },
          ),
        ],
      );
    return flat
        ? content
        : _DashboardCard(
            padding: const EdgeInsets.all(V3Layout.cardPadding),
            child: content,
          );
  }
}

/// One gauge cell: an icon+label line over a tabular-figure value.
class _Metric extends StatelessWidget {
  const _Metric({
    required this.label,
    required this.value,
    required this.icon,
    required this.color,
  });
  final String label;
  final String value;
  final IconData icon;
  final Color color;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // Stat tile: icon + label on a quiet line, value below, both centered.
    // The four equal zones make the centered tiles read symmetric.
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, color: color, size: 15),
            const SizedBox(width: 5),
            Flexible(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: p.inkMuted,
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
          ],
        ),
        const SizedBox(height: 6),
        Text(
          value,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          // Headline-level numerals with tabular figures: live gauges read
          // as data, and B/s updates never jiggle the glyph columns.
          style: TextStyle(
            color: p.ink,
            fontSize: 22,
            fontWeight: FontWeight.w700,
            fontFeatures: const [FontFeature.tabularFigures()],
          ),
        ),
      ],
    );
  }
}


class _PlanSummary extends StatelessWidget {
  const _PlanSummary({required this.controller, this.flat = false});
  final AppController controller;

  /// When true the summary renders bare (the glass panel supplies the
  /// surface); the desktop workspace uses this form.
  final bool flat;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final plan = PlanPresentation.fromController(controller);
    final total = controller.traffic.totalGb;
    final used = controller.traffic.usedGb;
    final ratio = total > 0 ? (used / total).clamp(0.0, 1.0) : 0.0;
    // Countdown only from real expiry evidence, resolved exactly like the
    // card's own date label (subscription first, then account); a permanent
    // plan (null/0 expiry) and an unevidenced plan never get one.
    final expiryEpoch = PlanPresentation.expiryTimestampWithEvidence(
      accountExpiry: controller.accountDetails?.expiredAt,
      subscriptionExpiry: controller.expiredAt,
    );
    String? countdown;
    var expiryUrgent = false;
    if (plan.usable && expiryEpoch != null && expiryEpoch > 0) {
      final remaining = DateTime.fromMillisecondsSinceEpoch(
        expiryEpoch * 1000,
      ).difference(DateTime.now());
      if (remaining.inSeconds > 0) {
        final days = remaining.inDays;
        countdown = days >= 1
            ? v3Copy(
                context,
                zh: '剩余 $days 天',
                en: '$days days left',
                tw: '剩餘 $days 天',
              )
            : v3Copy(context, zh: '今日到期', en: 'Expires today', tw: '今日到期');
        expiryUrgent = remaining.inDays < 3;
      }
    }
    final content = Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header mirrors the current-node card: title left, the status
          // token (days countdown) right where that card shows its badge.
          Row(
            children: [
              Expanded(
                child: Text(
                  v3Copy(context, zh: '我的套餐', en: 'My plan', tw: '我的方案'),
                  style: TextStyle(
                    color: p.ink,
                    fontSize: 14,
                    fontWeight: FontWeight.w800,
                  ),
                ),
              ),
              if (countdown != null)
                Text(
                  countdown,
                  style: TextStyle(
                    color: expiryUrgent ? p.dangerInk : p.successInk,
                    fontSize: 11,
                    fontWeight: FontWeight.w700,
                  ),
                ),
            ],
          ),
          const SizedBox(height: 10),
          Row(
            crossAxisAlignment: CrossAxisAlignment.center,
            children: [
              Container(
                width: 42,
                height: 42,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: p.surfaceRaised,
                  borderRadius: BorderRadius.circular(V3Radius.field),
                ),
                child: Icon(AppIcons.gem, color: p.citrusInk, size: 21),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      plan.name,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: p.ink,
                        fontSize: 16,
                        fontWeight: FontWeight.w800,
                      ),
                    ),
                    const SizedBox(height: 4),
                    Text(
                      // An active plan needs no status word - the green
                      // countdown already says it. Abnormal states earn the
                      // suffix, except expiry: the expiry label already opens
                      // with that word. Kinds + localized labels, never the
                      // legacy Chinese display strings (round-3 audit N14).
                      plan.statusKind == PlanStatus.normal ||
                              plan.statusKind == PlanStatus.expired
                          ? v3PlanExpiryLabel(context, plan)
                          : '${v3PlanExpiryLabel(context, plan)} · ${v3PlanStatusLabel(context, plan.statusKind)}',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: plan.usable ? p.inkMuted : p.dangerInk,
                        fontSize: 11,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
          if (total > 0) ...[
            const SizedBox(height: 8),
            ClipRRect(
              borderRadius: BorderRadius.circular(V3Radius.card),
              // The bar sweeps from empty on load and glides between values
              // on refresh instead of jumping to the new fill.
              child: TweenAnimationBuilder<double>(
                tween: Tween(begin: 0, end: ratio),
                duration: v3ReducedMotion(context)
                    ? Duration.zero
                    // Bespoke 700ms: a full-track gauge sweep needs more
                    // runway than V3Motion.slow or it reads as a blink.
                    : const Duration(milliseconds: 700),
                curve: Curves.easeOutCubic,
                builder: (context, swept, _) => LinearProgressIndicator(
                  value: swept,
                  minHeight: 9,
                  color: p.success,
                  backgroundColor: p.surfaceRaised,
                ),
              ),
            ),
            const SizedBox(height: 7),
            Row(
              children: [
                Expanded(
                  child: Text(
                    v3Copy(
                      context,
                      zh: '已用 ${used.toStringAsFixed(1)} GB / 共 ${total.toStringAsFixed(1)} GB',
                      en: '${used.toStringAsFixed(1)} GB used / ${total.toStringAsFixed(1)} GB',
                      tw: '已用 ${used.toStringAsFixed(1)} GB / 共 ${total.toStringAsFixed(1)} GB',
                    ),
                    style: TextStyle(color: p.inkMuted, fontSize: 11),
                  ),
                ),
                Text(
                  v3Copy(
                    context,
                    zh: '剩余 ${controller.traffic.remainGb.toStringAsFixed(1)} GB',
                    en: '${controller.traffic.remainGb.toStringAsFixed(1)} GB left',
                    tw: '剩餘 ${controller.traffic.remainGb.toStringAsFixed(1)} GB',
                  ),
                  style: TextStyle(color: p.ink, fontSize: 11),
                ),
              ],
            ),
          ] else
            Text(
              v3Copy(
                context,
                zh: '暂无流量数据',
                en: 'No traffic data',
                tw: '暫無流量資料',
              ),
              style: TextStyle(color: p.inkMuted, fontSize: 11),
            ),
        ],
      );
    return flat
        ? content
        : _DashboardCard(
            padding: const EdgeInsets.all(V3Layout.cardPadding),
            child: content,
          );
  }
}

/// The protection badge's color (see [_protectionLabel] for the wording):
/// green once the tunnel is up, amber while busy, red only when a real fault
/// exposes the tunnel, quiet gray for plain idle.
Color _protectionColor(V3Palette p, ConnectionStatus status) => switch (status) {
      ConnectionStatus.connected => p.success,
      ConnectionStatus.connecting ||
      ConnectionStatus.disconnecting => p.warning,
      ConnectionStatus.error => p.danger,
      ConnectionStatus.disconnected => p.inkMuted,
    };

/// Protection wording for the connection card's corner badge — not a
/// connection echo (the orb button already shows the live state).
String _protectionLabel(BuildContext context, ConnectionStatus status) =>
    switch (status) {
      ConnectionStatus.connected => v3Copy(
        context,
        zh: '保护中',
        en: 'Protected',
        tw: '保護中',
      ),
      ConnectionStatus.connecting || ConnectionStatus.disconnecting => v3Copy(
        context,
        zh: '处理中',
        en: 'Processing',
        tw: '處理中',
      ),
      ConnectionStatus.disconnected || ConnectionStatus.error => v3Copy(
        context,
        zh: '未保护',
        en: 'Unprotected',
        tw: '未保護',
      ),
    };

String _modeTitle(BuildContext context, ProxyMode mode) => switch (mode) {
  ProxyMode.rule => v3Copy(context, zh: '规则', en: 'Rules', tw: '規則'),
  ProxyMode.global => v3Copy(context, zh: '全局', en: 'Global', tw: '全域'),
  ProxyMode.direct => v3Copy(context, zh: '直连', en: 'Direct', tw: '直連'),
};

/// The routing control's glyph per mode: a rule set, the whole globe, a
/// direct link.
IconData _modeIcon(ProxyMode mode) => switch (mode) {
  ProxyMode.rule => AppIcons.sliders,
  ProxyMode.global => AppIcons.globe,
  ProxyMode.direct => AppIcons.link,
};
String _networkModeLabel(BuildContext context, NetworkMode mode) => v3Copy(
  context,
  zh: mode == NetworkMode.tun ? 'TUN 模式' : '系统代理',
  en: mode == NetworkMode.tun ? 'TUN mode' : 'System proxy',
  tw: mode == NetworkMode.tun ? 'TUN 模式' : '系統代理',
);

String _speed(int value) {
  if (value >= 1024 * 1024) {
    return '${(value / 1024 / 1024).toStringAsFixed(1)} MB/s';
  }
  if (value >= 1024) return '${(value / 1024).toStringAsFixed(0)} KB/s';
  return '$value B/s';
}

/// Human-readable session usage: bytes → KB → MB → GB. Zero reads as
/// "0 MB" — the byte tier only ever shows before the core has moved anything,
/// and MB is the unit people actually expect on a usage gauge.
String _bytes(int value) {
  if (value >= 1024 * 1024 * 1024) {
    return '${(value / 1024 / 1024 / 1024).toStringAsFixed(2)} GB';
  }
  if (value >= 1024 * 1024) {
    return '${(value / 1024 / 1024).toStringAsFixed(1)} MB';
  }
  if (value > 0) {
    return '${(value / 1024).toStringAsFixed(value < 10240 ? 1 : 0)} KB';
  }
  return '0 MB';
}

String _duration(Duration d) =>
    '${d.inHours.toString().padLeft(2, '0')}:${(d.inMinutes % 60).toString().padLeft(2, '0')}:${(d.inSeconds % 60).toString().padLeft(2, '0')}';

```


## lib/v3/ui/v3_bottom_dock.dart

```dart
import 'package:material_ui/material_ui.dart';

import '../../app/app_controller.dart';
import '../../shared/theme/app_icons.dart';
import '../app/v3_nav.dart';
import '../theme/v3_motion.dart';
import '../theme/v3_palette.dart';

/// The phone dock: a white capsule with four tabs, where the current tab is a
/// solid ink pill holding its own icon and label.
///
/// This is the reference layout — icon over a 10px label, 58dp tall, full
/// capsule, one hairline and a soft shadow. Selection is a filled pill rather
/// than a tint, so the current tab stays readable in both brightness modes
/// without a second icon weight.
class V3BottomDock extends StatelessWidget {
  const V3BottomDock({
    super.key,
    required this.controller,
    required this.items,
  });

  final AppController controller;
  final List<V3NavItem> items;

  static const double height = 58;
  static const double _radius = 29;

  /// Total vertical space the dock occupies inside the shell's SafeArea:
  /// 6dp top/bottom padding around the 58dp capsule.
  static const double footprint = height + 12;

  /// Bottom clearance every primary tab's scroll container must reserve so
  /// the last card scrolls fully above the floating dock: the shell-injected
  /// bottom padding (dock height + system gesture inset) plus 24dp of
  /// breathing room.
  ///
  /// Read `padding.bottom`, not `viewPadding.bottom`: the shell's
  /// `Scaffold(extendBody: true)` clears viewPadding inside the body subtree
  /// and folds the dock + gesture inset into padding instead. Using the
  /// zeroed viewPadding here left floating pills a full gesture-bar short
  /// and let the dock cover them on real devices. `padding.bottom` already
  /// includes [footprint], so it must not be added again.
  static double clearance(BuildContext context) =>
      MediaQuery.paddingOf(context).bottom + 24;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    final selectedIndex = selectedPrimaryIndex(controller.page) ?? 0;
    return SafeArea(
      top: false,
      left: false,
      right: false,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(14, 6, 14, 6),
        child: Container(
          height: height,
          padding: const EdgeInsets.all(5),
          decoration: BoxDecoration(
            color: p.surface,
            borderRadius: BorderRadius.circular(_radius),
            border: Border.all(color: p.line.withValues(alpha: .7)),
            boxShadow: p.shadows,
          ),
          child: Row(
            children: [
              for (var i = 0; i < items.length; i++)
                Expanded(
                  child: _DockTab(
                    key: ValueKey('v3-dock-${items[i].page.name}'),
                    icon: items[i].icon,
                    label: items[i].localizedLabel(context),
                    selected: i == selectedIndex,
                    onTap: () => controller.goToPage(items[i].page),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _DockTab extends StatefulWidget {
  const _DockTab({
    super.key,
    required this.icon,
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  State<_DockTab> createState() => _DockTabState();
}

class _DockTabState extends State<_DockTab> {
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    final p = V3Palette.of(context);
    // Coral pill: the selected tab carries the brand accent, matching the
    // primary buttons. onLychee is the palette's on-coral foreground.
    final pill = p.lychee;
    final onPill = p.onLychee;
    final idle = _pressed ? p.ink : p.inkMuted;
    final duration = v3ReducedMotion(context)
        ? Duration.zero
        : const Duration(milliseconds: 220);

    return Semantics(
      button: true,
      selected: widget.selected,
      label: widget.label,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTapDown: (_) => setState(() => _pressed = true),
        onTapCancel: () => setState(() => _pressed = false),
        onTapUp: (_) => setState(() => _pressed = false),
        onTap: widget.onTap,
        child: AnimatedContainer(
          duration: duration,
          curve: V3Motion.ease,
          decoration: BoxDecoration(
            color: widget.selected ? pill : Colors.transparent,
            borderRadius: BorderRadius.circular(24),
          ),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                widget.icon,
                size: AppIconSize.lg,
                color: widget.selected ? onPill : idle,
              ),
              const SizedBox(height: 3),
              Text(
                widget.label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 10,
                  height: 1.1,
                  letterSpacing: .1,
                  fontWeight: widget.selected ? FontWeight.w700 : FontWeight.w500,
                  color: widget.selected ? onPill : idle,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

```
