// 负责发送邮件警报功能

//! 邮件告警功能模块
use std::io::Write;
use std::process::Command;

/// 调用msmtp发送邮件告警
pub fn send_email_alert(recipient: &str, subject: &str, body: &str) {
    println!("[告警] 准备发送邮件至 {}...", recipient);
    let email_content = format!("Subject: {}\n\n{}", subject, body);
    
    let mut child = match Command::new("msmtp")
        .arg(recipient)
        .stdin(std::process::Stdio::piped())
        .spawn() {
            Ok(child) => child,
            Err(e) => {
                eprintln!("[告警] 启动msmtp失败: {}. 请确认已在Buildroot中安装msmtp。", e);
                return;
            }
        };

    if let Some(mut stdin) = child.stdin.take() {
        if let Err(e) = stdin.write_all(email_content.as_bytes()) {
            eprintln!("[告警] 写入邮件内容失败: {}", e);
            return;
        }
    }

    match child.wait() {
        Ok(status) if status.success() => println!("[告警] 邮件发送成功！"),
        _ => eprintln!("[告警] 邮件发送失败。请检查/etc/msmtprc配置和网络连接。"),
    }
}