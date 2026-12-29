-- Only for the disposable QA backend. A local SMTP sink captures the real code.
INSERT INTO v2_settings(name,value) VALUES
('email_verify','1'),('invite_force','1'),('email_host','127.0.0.1'),
('email_port','7525'),('email_encryption','none'),('email_username',''),
('email_password',''),('email_from_address','qa-sender@example.org'),('login_popup_notice_id','0'),('ticket_image_upload_enable','0')
ON CONFLICT(name) DO UPDATE SET value=EXCLUDED.value;
INSERT INTO v2_invite_code(user_id,code,status)
SELECT id,'QA-INVITE',false FROM v2_user WHERE email='litchi-qa@example.org';
