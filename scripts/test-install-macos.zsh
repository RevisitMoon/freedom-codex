#!/bin/zsh
# Exercise the installer checks without launching or quitting any application.
set -eu
source "${0:A:h}/install-macos.zsh"

contains_proxy_flag "app --proxy-server=http://example.invalid:8800"
contains_proxy_flag "app --proxy-server=socks5://[::1]:9001 --other"
if contains_proxy_flag "app --proxy-server="; then exit 1; fi
if contains_proxy_flag "app --no-proxy-server"; then exit 1; fi

# Parse and run the same JXA against a nonexistent target.
(
    bundle_identifier="invalid.freedom-codex.fixture.$$"
    app="/nonexistent/fixture-$$.app"
    bundle_processes() { return 0; }
    quit_app
)
patch_is_current $'app\nFreedom Codex patch installed. Original App: example'
if patch_is_current $'app\nUnsupported version.'; then exit 1; fi
if (require_installable_state $'app\nUnsupported version.') 2>/dev/null; then exit 1; fi
require_installable_state $'app\nSupported signed original.'

proxy_launcher=""
require_proxy_ready
proxy_launcher="test.app"
configure_proxy_launcher() { proxy_executable=/usr/bin/false; }
running_with_proxy_flag() { return 0; }
if (restart_patched_with_proxy) 2>/dev/null; then exit 1; fi
configure_proxy_launcher() { proxy_executable=/usr/bin/true; }
restart_patched_with_proxy
[[ "$phase" == complete ]]

main_pid() { print 12; }
relaunch_app() { relaunched_pid=12; }
require_same_app() { return 0; }
installer=mock_status
mock_status() { print -r -- $'app\nFreedom Codex patch installed. Original App: example'; }
relaunch_after_install
[[ "$phase" == complete ]]
main_pid() { print 13; }
if (relaunch_after_install) 2>/dev/null; then exit 1; fi
print "Installer checks passed."
