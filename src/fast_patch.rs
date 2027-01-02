//! 为支持的桌面构建生成 Fast 档位入口和请求路径的定向修改。

use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, ensure};
use regex::bytes::{Captures, Regex, RegexBuilder};

use crate::asar::Archive;

#[cfg(unix)]
const LEGACY_ACCESS_CHUNKS: [u32; 12] = [
    25051, 29761, 209295, 209592, 268134, 274339, 510437, 563265, 634554, 662827, 887074, 904989,
];
#[cfg(unix)]
const LEGACY_REQUEST_CHUNKS: [u32; 7] = [36446, 204276, 208595, 306174, 325898, 731023, 837808];
#[cfg(unix)]
const LEGACY_HOST_CHUNK: u32 = 49792;
const ACCESS_CHUNKS_33106: [u32; 9] = [
    15417, 29761, 79584, 286750, 309286, 378472, 590930, 641634, 719845,
];
const REQUEST_CHUNKS_33106: [u32; 10] = [
    49304, 216971, 306174, 337991, 493950, 707353, 713880, 844882, 896565, 922429,
];
const HOST_CHUNK_33106: u32 = 400187;
const ACCESS_CHUNKS_33981: [u32; 8] = [23127, 29761, 34512, 479879, 637510, 784418, 887074, 906577];
const REQUEST_CHUNKS_33981: [u32; 5] = [264443, 313360, 325804, 456011, 993508];
const SETTINGS_CHUNKS_33981: [u32; 2] = [637510, 905476];
const HOST_CHUNK_33981: u32 = 710843;
#[cfg(unix)]
const ACCESS_CHUNKS_36969: [u32; 8] =
    [29761, 93020, 130707, 590326, 706350, 914097, 946735, 963280];
#[cfg(unix)]
const REQUEST_CHUNKS_36969: [u32; 10] = [
    143413, 247158, 266477, 402554, 456011, 497840, 521015, 586971, 846204, 985688,
];
#[cfg(unix)]
const SETTINGS_CHUNKS_36969: [u32; 2] = [905476, 963280];
#[cfg(unix)]
const HOST_CHUNK_36969: u32 = 952782;
#[cfg(unix)]
const ACCESS_CHUNKS_38623: [u32; 8] = [
    118736, 160267, 196000, 453616, 526419, 676662, 906517, 990328,
];
#[cfg(unix)]
const REQUEST_CHUNKS_38623: [u32; 8] = [
    17252, 246391, 315159, 455315, 456011, 488526, 802355, 837878,
];
#[cfg(unix)]
const ACCESS_CHUNKS_38863: [u32; 8] = [
    118736, 160267, 196000, 526419, 579485, 676662, 906517, 990328,
];
#[cfg(unix)]
const REQUEST_CHUNKS_38863: [u32; 9] = [
    17252, 136690, 246391, 315159, 456011, 488526, 802355, 837878, 896381,
];
#[cfg(unix)]
const SETTINGS_CHUNKS_38623: [u32; 2] = [526419, 905476];
#[cfg(unix)]
const HOST_CHUNK_38623: u32 = 448563;
const MAIN_HOST: &str = ".vite/build/app-server-host.js";
#[cfg(unix)]
const MAIN_HOST_38623: &str = ".vite/build/app-server-host-691-2f8ea49d22eb4c69.js";
#[cfg(unix)]
const MAIN_HOST_38863: &str = ".vite/build/app-server-host-691-1644e1dcb58326ef.js";

/// 官方 ASAR 中的渲染器资源布局。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RendererLayout {
    #[cfg(unix)]
    Legacy,
    Build33106,
    Build33981,
    #[cfg(unix)]
    Build36969,
    #[cfg(unix)]
    Build38623,
    #[cfg(unix)]
    Build38863,
    #[cfg(unix)]
    Build41015,
    #[cfg(unix)]
    Build46709,
    #[cfg(unix)]
    Build48034,
    #[cfg(unix)]
    Build49173,
    #[cfg(unix)]
    Build49946,
}

impl RendererLayout {
    fn includes_queued_tier(self) -> bool {
        #[cfg(unix)]
        if matches!(
            self,
            Self::Build36969
                | Self::Build38623
                | Self::Build38863
                | Self::Build41015
                | Self::Build46709
                | Self::Build48034
                | Self::Build49173
                | Self::Build49946
        ) {
            return true;
        }
        self == Self::Build33981
    }
}

/// 按桌面端读取 Fast 档位的入口选择对应的替换规则。
#[derive(Clone, Copy)]
enum FastRule {
    /// 解锁原生速度菜单的账户判断。
    Access,
    /// 让自定义供应商进入现有的请求档位检查。
    Request,
    /// 让本地供应商读取已经保存的档位。
    SavedTier,
    /// 保留排队消息明确指定的档位。
    QueuedTier,
    /// 让设置页索引读取供应商的实际档位。
    SpeedSettings,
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
                r#"return null;let \w=await \(0,\w\.Wr\)\(e,(?P<host>\w+),\{priority:"critical"\}\)"#,
                r#"(?:;return e\.query\.setData\(\w\.b9,\{authMethod:(?P<cached_account>\w+),hostId:(?P<cached_host>\w+)\})?"#,
            ),
            // 使用原有 resolver，同时保留前面的 Copilot 排除条件。
            Self::SavedTier => concat!(
                r#"await t\.isUsingCopilotInference\(\)\)return!1;"#,
                r#"(?P<gate>let (?P<account>\w+)=await e\.getAccount\(\{priority:"critical"\}\);"#,
                r#"return (?P<same1>\w+)\.account\?\.type==="chatgpt"\|\|"#,
                r#"(?P<same2>\w+)\.account\?\.type==="amazonBedrock")\},e\.getThreadModelProvider\("#,
            ),
            Self::QueuedTier => concat!(
                r#"if\(null==(?P<submission>\w+)\.serviceTier\)return null;"#,
                r#"(?P<gate>let\{account:(?P<account>\w+)\}=await e\.getAccount\(\{priority:"critical"\}\);"#,
                r#"return (?P<same1>\w+)\?\.type==="chatgpt"\|\|(?P<same2>\w+)\?\.type==="amazonBedrock")"#,
                r#"\?(?P<submission_same>\w+)\.serviceTier:null\}\)\(\),"#,
            ),
            Self::SpeedSettings => concat!(
                r#"section:"general-settings",id:"general-speed",title:\w+\.label,description:\w+\.description\}"#,
                r#".{1,140},(?P<primary>\w+)=(?P<resolve_primary>\w+)\(e,t\),\w+=e\(\w+\.Dc\),"#,
                r#"(?P<secondary>\w+)=(?P<resolve_secondary>\w+)\(e,\w+\);"#,
                r#"(?P<gate>if\(null==(?P<primary_same>\w+)\|\|null==(?P<secondary_same>\w+)\)return null;"#,
                r#"(?P<settings_body>.{1,2600}?function (?P<resolve>\w+)\(e,t\)\{let (?P<state>\w+)="#,
                r#""local"===t\?e\(\w+\.\$S\):e\((?P<host_store>\w+)\.bV,t\);"#,
                r#"if\(null==(?P<state1>\w+)\|\|\("authLoading"in (?P<state2>\w+)\?"#,
                r#"(?P<state3>\w+)\.authLoading:(?P<state4>\w+)\.isLoading\)\))return null;"#,
                r#"let\{authMethod:(?P<account>\w+)\}=(?P<state5>\w+);return(?:"#,
                r#""chatgpt"===(?P<same1>\w+)\|\|"personalAccessToken"===(?P<same2>\w+)\|\|"amazonBedrock"===(?P<same3>\w+)|"#,
                r#"\(0,\w+\.E\)\((?P<checked_account>\w+),"chatgpt","personalAccessToken","amazonBedrock"\))"#,
                r#"\?(?P<same4>\w+):null)\}"#,
            ),
        };
        Ok(RegexBuilder::new(source).unicode(false).build()?)
    }

    fn is_same_account(self, captures: &Captures<'_>) -> bool {
        let account = &captures["account"];
        let all_match = |names: &[&str]| {
            names.iter().all(|name| {
                captures
                    .name(name)
                    .is_some_and(|capture| capture.as_bytes() == account)
            })
        };
        match self {
            Self::Access => all_match(&["same1", "same2", "same3"]),
            Self::Request => {
                all_match(&["same1", "same2"])
                    && (&captures["host"] == b"t"
                        || (all_match(&["cached_account"])
                            && captures["host"] == captures["cached_host"]))
            }
            Self::SavedTier => all_match(&["same1", "same2"]),
            Self::QueuedTier => {
                all_match(&["same1", "same2"])
                    && captures["submission"] == captures["submission_same"]
            }
            Self::SpeedSettings => {
                (all_match(&["same1", "same2", "same3"]) || all_match(&["checked_account"]))
                    && all_match(&["same4"])
                    && captures["primary"] == captures["primary_same"]
                    && captures["secondary"] == captures["secondary_same"]
                    && ["resolve_primary", "resolve_secondary"]
                        .iter()
                        .all(|name| captures[*name] == captures["resolve"])
                    && ["state1", "state2", "state3", "state4", "state5"]
                        .iter()
                        .all(|name| captures[*name] == captures["state"])
            }
        }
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
        let gate = captures.name("gate").context("Fast 规则缺少替换位置。")?;
        let end = gate.end();
        let (range, extra) = match self {
            Self::Access => (
                end..end,
                format!(
                    r#"||{account}?.authMethod==="apikey"||({account}?.authMethod==null&&{account}?.requiresAuth===false)"#
                ),
            ),
            Self::Request => {
                let host = std::str::from_utf8(&captures["host"])?;
                (
                    end - 1..end - 1,
                    format!(r#"&&"apikey"!=={account}&&!({account}==null&&{host}==="local")"#),
                )
            }
            Self::SavedTier => (
                end..end,
                format!(
                    r#"||{account}.account?.type==="apiKey"||(e.getHostId()==="local"&&{account}.requiresOpenaiAuth===false)"#
                ),
            ),
            Self::QueuedTier => (
                gate.range(),
                format!(
                    r#"let {account}=await e.getAccount({{priority:"critical"}});return {account}.account?.type==="chatgpt"||{account}.account?.type==="amazonBedrock"||{account}.account?.type==="apiKey"||(e.getHostId()==="local"&&{account}.requiresOpenaiAuth===false)"#
                ),
            ),
            Self::SpeedSettings => {
                let primary = std::str::from_utf8(&captures["primary"])?;
                let secondary = std::str::from_utf8(&captures["secondary"])?;
                let body = std::str::from_utf8(&captures["settings_body"])?;
                let state = std::str::from_utf8(&captures["state"])?;
                let host_store = std::str::from_utf8(&captures["host_store"])?;
                // 已验证的本地无令牌模式以 null 为查询键，使用 undefined 表示尚未就绪。
                (
                    gate.range(),
                    format!(
                        r#"if(void 0==={primary}||void 0==={secondary})return null;{body}return void 0;let{{authMethod:{account}}}={state};return"chatgpt"==={account}||"personalAccessToken"==={account}||"amazonBedrock"==={account}||"apikey"==={account}?{account}:"local"===t&&null=={account}&&e({host_store}.bV,t)?.account?.requiresOpenaiAuth===false?null:void 0"#
                    ),
                )
            }
        };
        let mut output = Vec::with_capacity(source.len() + extra.len());
        output.extend_from_slice(&source[..range.start]);
        output.extend_from_slice(extra.as_bytes());
        output.extend_from_slice(&source[range.end..]);
        Ok(output)
    }
}

/// 根据实际构建找到 Fast 菜单、请求校验与档位读取的渲染器资源。
pub(crate) fn renderer_replacements(
    archive: &Archive,
    layout: RendererLayout,
) -> Result<Vec<(String, Vec<u8>)>> {
    let (access, requests, host, settings): (&[u32], &[u32], u32, &[u32]) = match layout {
        #[cfg(unix)]
        RendererLayout::Legacy => (
            &LEGACY_ACCESS_CHUNKS,
            &LEGACY_REQUEST_CHUNKS,
            LEGACY_HOST_CHUNK,
            &[],
        ),
        RendererLayout::Build33106 => (
            &ACCESS_CHUNKS_33106,
            &REQUEST_CHUNKS_33106,
            HOST_CHUNK_33106,
            &[],
        ),
        RendererLayout::Build33981 => (
            &ACCESS_CHUNKS_33981,
            &REQUEST_CHUNKS_33981,
            HOST_CHUNK_33981,
            &SETTINGS_CHUNKS_33981,
        ),
        #[cfg(unix)]
        RendererLayout::Build36969 => (
            &ACCESS_CHUNKS_36969,
            &REQUEST_CHUNKS_36969,
            HOST_CHUNK_36969,
            &SETTINGS_CHUNKS_36969,
        ),
        #[cfg(unix)]
        RendererLayout::Build38623 => (
            &ACCESS_CHUNKS_38623,
            &REQUEST_CHUNKS_38623,
            HOST_CHUNK_38623,
            &SETTINGS_CHUNKS_38623,
        ),
        #[cfg(unix)]
        RendererLayout::Build46709 => (&[], &[], 749749, &[]),
        #[cfg(unix)]
        RendererLayout::Build48034 | RendererLayout::Build49173 | RendererLayout::Build49946 => {
            (&[], &[], 509236, &[])
        }
        #[cfg(unix)]
        RendererLayout::Build41015 => (&[], &[], 785732, &[]),
        #[cfg(unix)]
        RendererLayout::Build38863 => (
            &ACCESS_CHUNKS_38863,
            &REQUEST_CHUNKS_38863,
            HOST_CHUNK_38623,
            &SETTINGS_CHUNKS_38623,
        ),
    };
    let includes_queued_tier = layout.includes_queued_tier();
    let host = std::slice::from_ref(&host);
    let rules = [
        (FastRule::Access, access),
        (FastRule::Request, requests),
        (FastRule::SavedTier, host),
        (
            FastRule::QueuedTier,
            if includes_queued_tier { host } else { &[] },
        ),
        (FastRule::SpeedSettings, settings),
    ];
    let targets: HashSet<_> = rules.iter().flat_map(|(_, chunks)| chunks.iter()).collect();
    let chunk_path = regex::Regex::new(r"\Awebview/assets/async/([0-9]+)\.[0-9a-f]+\.js\z")?;
    let mut bundled = HashMap::with_capacity(targets.len());
    for path in archive.paths() {
        let Some(captures) = chunk_path.captures(path) else {
            continue;
        };
        let Ok(chunk) = captures[1].parse::<u32>() else {
            continue;
        };
        if targets.contains(&chunk) {
            ensure!(
                bundled.insert(chunk, path).is_none(),
                "渲染包编号 {chunk} 对应多个条目。"
            );
        }
    }
    ensure!(
        bundled.len() == targets.len(),
        "应用归档缺少预期的 Fast 条目。"
    );
    let mut replacements: Vec<(String, Vec<u8>)> = Vec::with_capacity(targets.len());
    for (rule, chunks) in rules {
        if chunks.is_empty() {
            continue;
        }
        let pattern = rule.pattern()?;
        for chunk in chunks {
            let path = bundled[chunk];
            if let Some((_, source)) = replacements.iter_mut().find(|(name, _)| name == path) {
                *source = rule.replacement(source, &pattern, path)?;
                continue;
            }
            let source = archive
                .read(path)
                .with_context(|| format!("无法读取 ASAR 条目 {path}。"))?;
            replacements.push((path.to_owned(), rule.replacement(&source, &pattern, path)?));
        }
    }
    Ok(replacements)
}

/// 修改 app.asar 中的主进程档位逻辑。
pub(crate) fn host_replacement(
    archive: &Archive,
    layout: RendererLayout,
) -> Result<(String, Vec<u8>)> {
    let path = match layout {
        #[cfg(unix)]
        RendererLayout::Build38623 => MAIN_HOST_38623,
        #[cfg(unix)]
        RendererLayout::Build38863 => MAIN_HOST_38863,
        #[cfg(unix)]
        RendererLayout::Build46709 => ".vite/build/app-server-host.js",
        #[cfg(unix)]
        RendererLayout::Build48034 | RendererLayout::Build49173 | RendererLayout::Build49946 => {
            ".vite/build/app-server-host-816-2264cb0fd84206d7.js"
        }
        #[cfg(unix)]
        RendererLayout::Build41015 => ".vite/build/app-server-host-525-4e1bd219c5848b40.js",
        _ => MAIN_HOST,
    };
    let rule = FastRule::SavedTier;
    let source = archive.read(path)?;
    let mut patched = rule.replacement(&source, &rule.pattern()?, path)?;
    if layout.includes_queued_tier() {
        let rule = FastRule::QueuedTier;
        patched = rule.replacement(&patched, &rule.pattern()?, path)?;
    }
    Ok((path.to_owned(), patched))
}

#[cfg(test)]
mod tests {
    use super::FastRule;

    #[test]
    fn request_gate_preserves_legacy_host_alias() {
        let rule = FastRule::Request;
        let pattern = rule.pattern().unwrap();
        let source = br#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r)return null;let o=await (0,i.Wr)(e,t,{priority:"critical"})"#;

        let patched = rule.replacement(source, &pattern, "legacy chunk").unwrap();

        assert_eq!(
            patched,
            br#"if("chatgpt"!==r&&"personalAccessToken"!==r&&"amazonBedrock"!==r&&"apikey"!==r&&!(r==null&&t==="local"))return null;let o=await (0,i.Wr)(e,t,{priority:"critical"})"#
        );
    }

    #[test]
    fn request_gate_uses_the_host_alias_shared_by_the_cache() {
        let rule = FastRule::Request;
        let pattern = rule.pattern().unwrap();
        let source = br#"if("chatgpt"!==t&&"personalAccessToken"!==t&&"amazonBedrock"!==t)return null;let a=await (0,i.Wr)(e,r,{priority:"critical"});return e.query.setData(i.b9,{authMethod:t,hostId:r},a),(0,o.W6)(a)"#;

        let patched = rule.replacement(source, &pattern, "38863 chunk").unwrap();

        assert_eq!(
            patched,
            br#"if("chatgpt"!==t&&"personalAccessToken"!==t&&"amazonBedrock"!==t&&"apikey"!==t&&!(t==null&&r==="local"))return null;let a=await (0,i.Wr)(e,r,{priority:"critical"});return e.query.setData(i.b9,{authMethod:t,hostId:r},a),(0,o.W6)(a)"#
        );

        let unexpected_host = std::str::from_utf8(source)
            .unwrap()
            .replace("hostId:r", "hostId:e");
        assert!(
            rule.replacement(unexpected_host.as_bytes(), &pattern, "38863 chunk")
                .is_err()
        );
    }
}
