-- Synthetic disposable PostgreSQL only; no real account or payment.
INSERT INTO v2_settings(name,value) VALUES
('app_url','https://example.com'),('subscribe_url','https://localhost:7443'),
('currency','USD'),('currency_symbol','$'),('email_verify','0'),
('captcha_enable','0'),('stop_register','0'),('invite_force','0')
ON CONFLICT(name) DO UPDATE SET value=EXCLUDED.value;
INSERT INTO v2_server_group(name) VALUES('Litchi QA group');
INSERT INTO v2_plan(group_id,name,transfer_enable,prices,show,sell,renew,device_limit)
SELECT id,'Litchi QA',10737418240,'{"monthly":1299}',true,true,true,3
FROM v2_server_group WHERE name='Litchi QA group';
INSERT INTO v2_server("type",group_ids,name,host,port,server_port,protocol_settings,tags,show,enabled)
SELECT 'shadowsocks',jsonb_build_array(id),'Litchi QA node','127.0.0.1','34567',34567,'{"cipher":"aes-128-gcm"}','["QA display tag"]',true,true
FROM v2_server_group WHERE name='Litchi QA group';

-- EPay only constructs a synthetic signed redirect; the QA client never follows it.
UPDATE v2_plugins SET is_enabled=true WHERE code='epay';
INSERT INTO v2_payment(uuid,payment,name,config,handling_fee_fixed,handling_fee_percent_bps,enable)
VALUES('00000000-0000-4000-8000-000000000007','EPay','Litchi QA gateway',
'{"url":"https://example.com","pid":"qa-merchant","key":"qa-only-not-a-real-payment-key","type":"alipay"}',15,250,true);
INSERT INTO v2_coupon(code,name,"type",value,show,started_at,ended_at)
VALUES('LITCHI-QA','QA coupon',1,199,true,NOW()-INTERVAL '1 day',NOW()+INTERVAL '1 day');

-- Real support/content fixtures, not production notices.
INSERT INTO v2_settings(name,value) VALUES ('ticket_image_upload_enable','1'),('ticket_must_wait_reply','0'),('login_popup_notice_id','-1')
ON CONFLICT(name) DO UPDATE SET value=EXCLUDED.value;
INSERT INTO v2_notice(sort,title,content,show) SELECT i,'QA notice '||i::text,'<p>QA notice body</p>',true FROM generate_series(1,6) i;
INSERT INTO v2_notice(sort,title,content,show) VALUES(0,'QA hidden notice','hidden',false);
INSERT INTO v2_knowledge(language,category,title,body,sort,show) VALUES
('zh-CN','QA help','QA unique article','<p>Actual QA help content</p>',1,true),
('zh-CN','QA help','QA hidden article','hidden',2,false),
('en-US','QA help','QA English article','English',3,true);

INSERT INTO v2_gift_card_template(name,"type",rewards,admin_id) VALUES('QA gift',1,'{"balance":345,"transfer_enable":2.5}',1);
INSERT INTO v2_gift_card_code(template_id,code) SELECT id,'QA-GIFT-2026' FROM v2_gift_card_template WHERE name='QA gift';
INSERT INTO v2_settings(name,value) VALUES('invite_gen_limit','1'),('commission_withdraw_limit','10'),('commission_withdraw_method','["QA transfer"]'),('withdraw_close_enable','0') ON CONFLICT(name) DO UPDATE SET value=EXCLUDED.value;

-- Local synthetic Bot API only (explicit private API setting in disposable DB).
INSERT INTO v2_settings(name,value) VALUES
('telegram_bot_token','123456789:QA_ONLY_SYNTHETIC_TOKEN'),
('telegram_api_base','http://127.0.0.1:7455'),
('telegram_api_base_allow_private','1')
ON CONFLICT(name) DO UPDATE SET value=EXCLUDED.value;
