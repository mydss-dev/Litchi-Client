UPDATE v2_user SET plan_id=p.id,group_id=p.group_id,transfer_enable=10737418240,
 balance=12345,u=123,d=456,device_limit=3,expired_at=NOW()+INTERVAL '30 days'
FROM v2_plan p WHERE p.name='Litchi QA' AND email='litchi-qa@example.org';
