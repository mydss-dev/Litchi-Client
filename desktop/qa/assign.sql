UPDATE v2_user SET plan_id=p.id,group_id=p.group_id,transfer_enable=10737418240,
 balance=12345,u=123,d=456,device_limit=3,expired_at=NOW()+INTERVAL '30 days'
FROM v2_plan p WHERE p.name='Litchi QA' AND email='litchi-qa@example.org';
UPDATE v2_user SET commission_balance=2500 WHERE email='litchi-qa@example.org';
INSERT INTO v2_user(email,password,uuid,token,invite_user_id)
SELECT 'qa-referral-fixture@example.org','not-a-login-hash','00000000-0000-4000-8000-000000000023','qa-referral-fixture-token',id
FROM v2_user WHERE email='litchi-qa@example.org';
INSERT INTO v2_commission_log(invite_user_id,user_id,trade_no,order_amount,get_amount,created_at)
SELECT i.id,u.id,'QA-COMMISSION-'||n,1000+n,100+n,NOW()-n*INTERVAL '1 day'
FROM v2_user i CROSS JOIN v2_user u CROSS JOIN generate_series(1,11) n
WHERE i.email='litchi-qa@example.org' AND u.email='qa-referral-fixture@example.org';
INSERT INTO v2_stat_user(user_id,server_rate_bps,u,d,record_at)
SELECT id,12500,1000,2000,NOW() FROM v2_user WHERE email='litchi-qa@example.org';
INSERT INTO v2_stat_user(user_id,server_rate_bps,u,d,record_at)
SELECT id,0,0,0,NOW() FROM v2_user WHERE email='litchi-qa@example.org';
INSERT INTO v2_stat_user(user_id,server_rate_bps,u,d,record_at)
SELECT id,10000,333,444,NOW()-INTERVAL '2 months' FROM v2_user WHERE email='litchi-qa@example.org';
INSERT INTO v2_stat_user(user_id,server_rate_bps,u,d,record_at)
SELECT id,10000,999,999,NOW() FROM v2_user WHERE email='qa-referral-fixture@example.org';
