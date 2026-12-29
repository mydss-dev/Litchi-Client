-- Synthetic disposable PostgreSQL only; no real account or payment.
INSERT INTO v2_settings(name,value) VALUES
('app_url','https://localhost:7443'),('subscribe_url','https://localhost:7443'),
('currency','USD'),('currency_symbol','$'),('email_verify','0'),
('captcha_enable','0'),('stop_register','0'),('invite_force','0')
ON CONFLICT(name) DO UPDATE SET value=EXCLUDED.value;
INSERT INTO v2_server_group(name) VALUES('Litchi QA group');
INSERT INTO v2_plan(group_id,name,transfer_enable,prices,show,sell,renew,device_limit)
SELECT id,'Litchi QA',10737418240,'{"monthly":1299}',true,true,true,3
FROM v2_server_group WHERE name='Litchi QA group';
INSERT INTO v2_server("type",group_ids,name,host,port,server_port,protocol_settings,show,enabled)
SELECT 'shadowsocks',jsonb_build_array(id),'Litchi QA node','127.0.0.1','34567',34567,'{"cipher":"aes-128-gcm"}',true,true
FROM v2_server_group WHERE name='Litchi QA group';
