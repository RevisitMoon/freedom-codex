//! 为支持的桌面构建生成 Fast 档位入口和请求路径的定向修改。

use std::collections::HashMap;

use anyhow::{Context, Result, ensure};
use regex::bytes::{Captures, Regex, RegexBuilder};

use crate::{app::SupportedBuild, asar::Archive};

const LEGACY_ACCESS_CHUNKS: [u32; 12] = [
    25051, 29761, 209295, 209592, 268134, 274339, 510437, 563265, 634554, 662827, 887074, 904989,
];
const LEGACY_REQUEST_CHUNKS: [u32; 7] = [36446, 204276, 208595, 306174, 325898, 731023, 837808];
const LEGACY_HOST_CHUNK: u32 = 49792;
const SPLIT_ACCESS_CHUNKS: [u32; 9] = [
    15417, 29761, 79584, 286750, 309286, 378472, 590930, 641634, 719845,
];
const SPLIT_REQUEST_CHUNKS: [u32; 10] = [
    49304, 216971, 306174, 337991, 493950, 707353, 713880, 844882, 896565, 922429,
];
const SPLIT_HOST_CHUNK: u32 = 400187;
const MAIN_HOST: &str = ".vite/build/app-server-host.js";

/// 按桌面端读取 Fast 档位的入口选择对应的替换规则。
#[derive(Clone, Copy)]
enum FastRule {
    /// 解锁原生速度菜单的账户判断。
    Access,
    /// 让自定义供应商进入现有的请求档位检查。
    Request,
    /// 让本地供应商读取已经保存的档位。
    SavedTier,
}

impl FastRule {
    fn pattern(self) -> Result<Regex> {
        let source = match self {
            // 只扩展账户种类，保留配置约束和模型能力判断。
            Self::Access => concat!(
                r#"(?P<gate>(?P<account>\w+)\?\.authMethod==="chatgpt"\|\|"#,
                r#"(?P<same1>\w+)\?\.authMethod==="personalAccessToken"\|\|"#,
                r#"(?P<same2>\w+)\?\.authMethod==="amazonBedrock"),\w+=(?P<same3>\w+)\?\.authMethod\?\?null"#,
            ),
            Self::Request => concat!(
                r#"(?P<gate>if\("chatgpt"!==(?P<account>\w+)&&"personalAccessToken"!=="#,
                r#"(?P<same1>\w+)&&"amazonBedrock"!==(?P<same2>\w+)\))"#,
                r#"return null;let \w=await \(0,\w\.Wr\)\(e,t,\{priority:"critical"\}\)"#,
            ),
            // 使用原有 resolver，同时保留前面的 Copilot 排除条件。
            Self::SavedTier => concat!(
                r#"await t\.isUsingCopilotInference\(\)\)return!1;"#,
                r#"(?P<gate>let (?P<account>\w+)=await e\.getAccount\(\{priority:"critical"\}\);"#,
                r#"return (?P<same1>\w+)\.account\?\.type==="chatgpt"\|\|"#,
                r#"(?P<same2>\w+)\.account\?\.type==="amazonBedrock")\},e\.getThreadModelProvider\("#,
            ),
        };
        Ok(RegexBuilder::new(source).unicode(false).build()?)
    }

    fn is_same_account(self, captures: &Captures<'_>) -> bool {
        let account = &captures["account"];
        account == &captures["same1"]
            && account == &captures["same2"]
            && (!matches!(self, Self::Access) || account == &captures["same3"])
    }

    fn replacement(self, source: &[u8], pattern: &Regex, path: &str) -> Result<Vec<u8>> {
        let mut matches = pattern
            .captures_iter(source)
            .filter(|captures| self.is_same_account(captures));
        let captures = matches
            .next()
            .with_context(|| format!("找不到 {path} 中的 Fast 规则。"))?;
        ensure!(
            matches.next().is_none(),
            "{path} 内有多个 Fast 规则匹配位置。"
        );
        let account = std::str::from_utf8(&captures["account"])?;
        let end = captures
            .name("gate")
            .context("Fast 规则缺少插入位置。")?
            .end();
        let (offset, extra) = match self {
            Self::Access => (
                end,
                format!(
                    r#"||{account}?.authMethod==="apikey"||({account}?.authMethod==null&&{account}?.requiresAuth===false)"#
                ),
            ),
            Self::Request => (
                end - 1,
                format!(r#"&&"apikey"!=={account}&&!({account}==null&&t==="local")"#),
            ),
            Self::SavedTier => (
                end,
                format!(
                    r#"||{account}.account?.type==="apiKey"||(e.getHostId()==="local"&&{account}.requiresOpenaiAuth===false)"#
                ),
            ),
        };
        let mut output = Vec::with_capacity(source.len() + extra.len());
        output.extend_from_slice(&source[..offset]);
        output.extend_from_slice(extra.as_bytes());
        output.extend_from_slice(&source[offset..]);
        Ok(output)
    }
}

/// 根据实际构建找到 Fast 菜单、请求校验与档位读取的渲染器资源。
pub(crate) fn renderer_replacements(
    archive: &Archive,
    build: SupportedBuild,
) -> Result<Vec<(String, Vec<u8>)>> {
    let (access, requests, host): (&[u32], &[u32], u32) = if build.split_webview() {
        (
            &SPLIT_ACCESS_CHUNKS,
            &SPLIT_REQUEST_CHUNKS,
            SPLIT_HOST_CHUNK,
        )
    } else {
        (
            &LEGACY_ACCESS_CHUNKS,
            &LEGACY_REQUEST_CHUNKS,
            LEGACY_HOST_CHUNK,
        )
    };
    let chunk_path = regex::Regex::new(r"\Awebview/assets/async/([0-9]+)\.[0-9a-f]+\.js\z")?;
    let expected = access.len() + requests.len() + 1;
    let mut bundled = HashMap::with_capacity(expected);
    for path in archive.paths() {
        let Some(captures) = chunk_path.captures(path) else {
            continue;
        };
        let Ok(chunk) = captures[1].parse::<u32>() else {
            continue;
        };
        if access.contains(&chunk) || requests.contains(&chunk) || chunk == host {
            ensure!(
                bundled.insert(chunk, path).is_none(),
                "渲染包编号 {chunk} 对应多个条目。"
            );
        }
    }
    ensure!(bundled.len() == expected, "应用归档缺少预期的 Fast 条目。");

    let rules = [
        (FastRule::Access, access),
        (FastRule::Request, requests),
        (FastRule::SavedTier, std::slice::from_ref(&host)),
    ];
    let mut replacements = Vec::with_capacity(expected);
    for (rule, chunks) in rules {
        let pattern = rule.pattern()?;
        for chunk in chunks {
            let path = bundled[chunk];
            let source = archive
                .read(path)
                .with_context(|| format!("无法读取 ASAR 条目 {path}。"))?;
            replacements.push((path.to_owned(), rule.replacement(&source, &pattern, path)?));
        }
    }
    Ok(replacements)
}

/// 主进程的档位读取逻辑仍在 app.asar，独立于渲染器的打包方式。
pub(crate) fn host_replacement(archive: &Archive) -> Result<(String, Vec<u8>)> {
    let rule = FastRule::SavedTier;
    let source = archive.read(MAIN_HOST)?;
    let patched = rule.replacement(&source, &rule.pattern()?, MAIN_HOST)?;
    Ok((MAIN_HOST.to_owned(), patched))
}
