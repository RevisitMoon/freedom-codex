#!/bin/zsh
set -eu
set -o pipefail
umask 077

app=/Applications/ChatGPT.app
app_plist="$app/Contents/Info.plist"
script_name="${0:t}"

usage() {
    print -r -- "Usage: $script_name FREEDOM_CODEX [--launcher ANYPROXY_LAUNCHER.app] [--wait-for-exit]"
    print -r -- "Stage the patch, then queue installation and relaunch of $app."
    print -r -- "The optional anyProxy launcher must be build 3 or later and target $app."
    print -r -- "With --wait-for-exit, the worker waits for the App to exit on its own."
    print -r -- "An App with the current patch only restarts to apply a requested proxy."
}

fail() {
    print -u2 -r -- "$*"
    exit 1
}

plist_value() {
    /usr/libexec/PlistBuddy -c "Print $1" "$2"
}

require_same_app() {
    local actual_build actual_version actual_executable actual_identifier
    actual_build="$(plist_value CFBundleVersion "$app_plist")" &&
        actual_version="$(plist_value CFBundleShortVersionString "$app_plist")" &&
        actual_executable="$(plist_value CFBundleExecutable "$app_plist")" &&
        actual_identifier="$(plist_value CFBundleIdentifier "$app_plist")" ||
        fail "Could not read the selected App's current metadata."
    [[ "$actual_build" == "$expected_build" && "$actual_version" == "$expected_version" &&
       "$actual_executable" == "$executable_name" && "$actual_identifier" == "$bundle_identifier" ]] ||
        fail "The selected App changed after staging. Run the installer again."
}

require_stage() {
    [[ -f "${staged_app:h}/receipt.json" && -d "$staged_app" ]] ||
        fail "The staged patch or its receipt is missing. Run the installer again."
}

require_installable_state() {
    local state="$1"
    [[ "$state" == *$'\nSupported signed original.'* ||
       "$state" == *$'\nEarlier Freedom Codex Fast patch installed. Sidebar update available.'* ||
       "$state" == *$'\nEarlier Freedom Codex patch installed. Desktop update available.'* ]] ||
        fail "The selected App must be a supported signed original or a verified upgradable patch."
}

patch_is_current() {
    [[ "$1" == *$'\nFreedom Codex patch installed.'* ]]
}

configure_proxy_launcher() {
    local launcher_plist="$proxy_launcher/Contents/Info.plist"
    local launcher_target launcher_identifier launcher_build launcher_executable
    [[ "$proxy_launcher" == *.app && "$proxy_launcher" != "${app:A}" && -f "$launcher_plist" ]] ||
        fail "Select an existing anyProxy launcher .app: $proxy_launcher"
    launcher_target="$(plist_value AnyProxyTargetPath "$launcher_plist" 2>/dev/null)" ||
        fail "The launcher is missing its anyProxy target configuration: $proxy_launcher"
    launcher_identifier="$(plist_value AnyProxyTargetBundleIdentifier "$launcher_plist" 2>/dev/null)" ||
        fail "The launcher is missing its anyProxy bundle identifier: $proxy_launcher"
    [[ "${launcher_target:A}" == "${app:A}" && "$launcher_identifier" == "$bundle_identifier" ]] ||
        fail "The anyProxy launcher must target $app."
    launcher_build="$(plist_value CFBundleVersion "$launcher_plist")" ||
        fail "Could not read the anyProxy launcher build."
    [[ "$launcher_build" == <3-> ]] ||
        fail "Update the anyProxy launcher to build 3 or later before using it."
    launcher_executable="$(plist_value CFBundleExecutable "$launcher_plist")" ||
        fail "Could not read the anyProxy executable name."
    [[ -n "$launcher_executable" && "$launcher_executable" != */* ]] ||
        fail "The anyProxy launcher has an invalid executable name."
    proxy_executable="$proxy_launcher/Contents/MacOS/$launcher_executable"
    [[ -f "$proxy_executable" && -x "$proxy_executable" ]] ||
        fail "The anyProxy executable is missing or is not executable: $proxy_executable"
}

require_proxy_ready() {
    if [[ -n "$proxy_launcher" ]]; then
        configure_proxy_launcher
        "$proxy_executable" --check ||
            fail "The anyProxy preflight failed before the App was quit."
        print -r -- "Launcher preflight passed."
    fi
}

bundle_processes() {
    /bin/ps -axo pid=,ppid=,comm= | /usr/bin/awk -v bundle="$app/" '
        {
            parent[$1] = $2
            row = $0
            sub(/^[[:space:]]*[0-9]+[[:space:]]+[0-9]+[[:space:]]+/, "", row)
            sub(/[[:space:]]+$/, "", row)
            command[$1] = row
        }
        END {
            host = bundle "Contents/Resources/cua_node/bin/node_repl"
            cli = bundle "Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex"
            node = bundle "Contents/Resources/cua_node/bin/node"
            for (pid in command) {
                row = command[pid]
                if (index(row, bundle) != 1 || row == host) continue
                owner = parent[pid]
                if (row == cli && command[owner] == host) continue
                if (row == node && command[owner] == cli && command[parent[owner]] == host) continue
                print pid, row
            }
        }
    '
}

main_pid() {
    local process_list
    process_list="$(/bin/ps -axo pid=,comm=)" || return 1
    /usr/bin/awk -v executable="$app/Contents/MacOS/$executable_name" '
        {
            row = $0
            sub(/^[[:space:]]*[0-9]+[[:space:]]+/, "", row)
            sub(/[[:space:]]+$/, "", row)
            if (row == executable && !found) {
                print $1
                found = 1
            }
        }
    ' <<< "$process_list"
}

contains_proxy_flag() {
    local proxy_argument='(^|[[:space:]])--proxy-server=[^[:space:]]+'
    [[ "$1" =~ $proxy_argument ]]
}

has_proxy_flag() {
    local process_arguments
    process_arguments="$(/bin/ps -ww -p "$1" -o args=)" || return 1
    contains_proxy_flag "$process_arguments"
}

quit_app() {
    if ! /usr/bin/osascript -l JavaScript - "$bundle_identifier" "$app" <<'JXA'
ObjC.import("AppKit");
function run(args) {
    const [identifier, path] = args;
    const applications = $.NSRunningApplication.runningApplicationsWithBundleIdentifier(identifier);
    for (let i = 0; i < applications.count; i++) {
        const application = applications.objectAtIndex(i);
        if (ObjC.unwrap(application.bundleURL.path) === path && !application.terminate) {
            throw Error("Could not request the selected App to quit.");
        }
    }
}
JXA
    then
        fail "macOS could not request a graceful quit of $app."
    fi
    local processes
    for wait_attempt in {1..25}; do
        processes="$(bundle_processes)" || fail "Could not inspect running App processes."
        if [[ -z "$processes" ]]; then
            return 0
        fi
        /bin/sleep 1 || fail "Could not wait for the selected App to quit."
    done
    fail "Processes still using the selected App: $processes"
}

wait_or_quit_app() {
    if (( ! wait_for_exit )); then
        phase=quit
        quit_app
        return
    fi

    phase=waiting
    local processes
    while true; do
        processes="$(bundle_processes)" || fail "Could not inspect running App processes."
        if [[ -z "$processes" ]]; then
            print -r -- "The App has exited. Continuing."
            return
        fi
        if [[ ! -f "$run_directory/ready" ]]; then
            print -r -- "Waiting for $app to exit."
            print -r -- "waiting" > "$run_directory/ready" ||
                fail "Could not report that the worker is waiting."
        fi
        /bin/sleep 1 || fail "Could not wait for the selected App to quit."
    done
}

relaunch_app() {
    if [[ -n "$proxy_launcher" ]]; then
        "$proxy_executable" --no-alert || return 1
    else
        /usr/bin/open "$app" || return 1
    fi

    local pid
    for wait_attempt in {1..25}; do
        pid="$(main_pid; exit $?)" || return 1
        if [[ -n "$pid" ]]; then
            relaunched_pid="$pid"
            if [[ -z "$proxy_launcher" ]]; then
                print -r -- "App relaunched (PID $pid)."
                return 0
            fi
            if has_proxy_flag "$pid"; then
                print -r -- "App relaunched via selected launcher (PID $pid). Proxy flag present. Traffic unverified."
                return 0
            fi
            print -u2 -r -- "The App launched without the Electron proxy flag."
            return 1
        fi
        /bin/sleep 1 || return 1
    done
    print -u2 -r -- "Relaunch was requested, but the App's main process did not start."
    return 1
}

finish_worker() {
    local result=$?
    if (( recover )); then
        local pid
        # Explicitly return the process-query status inside zsh's EXIT trap.
        if ! pid="$(main_pid; exit $?)"; then
            print -u2 -r -- "Could not determine whether the App needs to be reopened."
        elif [[ -z "$pid" ]] && ! relaunch_app; then
            print -u2 -r -- "Could not verify recovery through ${proxy_launcher:-$app}."
        fi
    fi
    print -r -- "$result $phase" > "$run_directory/result"
    /bin/launchctl remove "$job" 2>/dev/null || true
}

running_with_proxy_flag() {
    local pid
    pid="$(main_pid)" || return 1
    [[ -n "$pid" ]] && has_proxy_flag "$pid"
}

relaunch_after_install() {
    phase=relaunch
    recover=0
    relaunch_app || fail "Could not verify relaunch through ${proxy_launcher:-$app}."
    phase=verify-relaunch
    require_same_app
    local confirmed_state
    confirmed_state="$("$installer" --app "$app" status)" || fail "Failed to verify the relaunched App."
    patch_is_current "$confirmed_state" || fail "The active App changed during relaunch."
    [[ -n "$relaunched_pid" && "$(main_pid)" == "$relaunched_pid" ]] ||
        fail "The relaunched App exited or restarted during verification."
    phase=complete
}

restart_patched_with_proxy() {
    require_proxy_ready
    if [[ -z "$proxy_launcher" ]] || running_with_proxy_flag; then
        phase=complete
        return 0
    fi

    require_same_app
    recover=1
    wait_or_quit_app
    require_same_app
    relaunch_after_install
}

install_worker() {
    installer="$1"
    proxy_launcher="$2"
    run_directory="$3"
    job="$4"
    expected_build="$5"
    expected_version="$6"
    executable_name="$7"
    bundle_identifier="$8"
    staged_app="$9"
    wait_for_exit="${10}"
    phase=preflight
    recover=0

    require_same_app
    local active_state install_output
    active_state="$("$installer" --app "$app" status)" ||
        fail "Could not verify the selected App before installation."
    print -r -- "$active_state"
    if patch_is_current "$active_state"; then
        restart_patched_with_proxy
        return 0
    fi
    require_installable_state "$active_state"
    require_stage
    /usr/bin/codesign --verify --deep --strict "$staged_app" ||
        fail "The staged App did not pass signature verification."
    require_proxy_ready
    require_same_app

    recover=1
    for attempt in {1..2}; do
        wait_or_quit_app
        phase=install
        require_same_app
        require_stage
        if install_output="$("$installer" --app "$app" install --staged-build "$expected_version-$expected_build" 2>&1)"; then
            print -r -- "$install_output"
            break
        fi
        print -u2 -r -- "$install_output"
        if (( attempt == 2 )) || [[ "$install_output" != *"Quit the selected App before swapping bundles: $app"* ]]; then
            exit 1
        fi
    done

    phase=verify
    active_state="$("$installer" --app "$app" status)" ||
        fail "Could not verify the installed patch."
    print -r -- "$active_state"
    patch_is_current "$active_state" ||
        fail "The post-install patch verification did not succeed."

    relaunch_after_install
}

# Allow the regression script to load the checks without running the installer.
if [[ "$ZSH_EVAL_CONTEXT" == *:file ]]; then
    return 0
fi

if [[ "${1:-}" == --worker ]]; then
    shift
    (( $# == 10 )) || fail "Invalid installation worker arguments."
    trap finish_worker EXIT
    # An explicit worker exit makes zsh run the top-level trap on failure.
    install_worker "$@" || exit $?
    exit 0
fi

if [[ "${1:-}" == --help || "${1:-}" == -h ]]; then
    usage
    exit 0
fi
if (( $# == 0 )); then
    usage >&2
    exit 2
fi

installer="${1:A}"
shift
[[ -f "$installer" && -x "$installer" ]] ||
    fail "The Freedom Codex executable is missing or is not executable: $installer"

proxy_launcher=""
wait_for_exit=0
while (( $# )); do
    case "$1" in
        --launcher)
            (( $# >= 2 )) && [[ -n "$2" ]] || fail "--launcher requires a .app path."
            proxy_launcher="${2:A}"
            shift 2
            ;;
        --wait-for-exit)
            wait_for_exit=1
            shift
            ;;
        *)
            usage >&2
            exit 2
            ;;
    esac
done

expected_build="$(plist_value CFBundleVersion "$app_plist")"
expected_version="$(plist_value CFBundleShortVersionString "$app_plist")"
executable_name="$(plist_value CFBundleExecutable "$app_plist")"
bundle_identifier="$(plist_value CFBundleIdentifier "$app_plist")"
[[ -n "$executable_name" && "$executable_name" != */* && -n "$bundle_identifier" ]] ||
    fail "The selected App has invalid bundle metadata."
active_state="$("$installer" --app "$app" status)"
print -r -- "$active_state"
staged_app=""
if patch_is_current "$active_state"; then
    if [[ -z "$proxy_launcher" ]]; then
        exit 0
    fi
    require_proxy_ready
    if running_with_proxy_flag; then
        print -r -- "Existing App retained. Proxy flag present. Launcher origin and traffic unverified."
        exit 0
    fi
else
    require_installable_state "$active_state"
    require_proxy_ready

    if ! stage_output="$("$installer" --app "$app" stage)"; then
        print -r -- "$stage_output"
        fail "Staging failed before any App processes were stopped."
    fi
    print -r -- "$stage_output"
    stage_line="${stage_output##*$'\n'}"
    [[ "$stage_line" == "Verified staged patch at "/*.app. ]] ||
        fail "The installer did not report a verified staged App."
    staged_app="${stage_line#Verified staged patch at }"
    staged_app="${staged_app%.}"
    require_stage
fi
require_same_app

run_directory="$(/usr/bin/mktemp -d /private/tmp/freedom-codex-install.XXXXXXXX)"
job=local.freedom-codex.install
script="${0:A}"
/bin/cp "$script" "$run_directory/install-macos.zsh"
/bin/launchctl submit -l "$job" -o "$run_directory/install.log" -e "$run_directory/error.log" \
    -- /bin/zsh "$run_directory/install-macos.zsh" --worker "$installer" "$proxy_launcher" \
    "$run_directory" "$job" "$expected_build" "$expected_version" "$executable_name" "$bundle_identifier" \
    "$staged_app" "$wait_for_exit"

print -r -- "Queued detached installation or relaunch for $app."
print -r -- "Logs and result: $run_directory"
print -r -- "The result file records the exit code and last installation phase."
if (( wait_for_exit )); then
    print -r -- "The worker writes 'waiting' to ready once it is waiting for the App to exit."
fi
