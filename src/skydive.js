// Keep the work profile out of the signed companion's login and launch protocol.
function freedomSkydive() {
  const app = tk.app, fs = rS, path = tv();
  const home = path.join(app.getPath("home"), ".codex-skydive");
  const data = path.join(home, "desktop");
  const bundle = path.resolve(app.getPath("exe"), "../../..");
  const stock = path.join(path.dirname(bundle), ".freedom-codex-" + path.basename(bundle, ".app"),
    "26.1212.41730-42668-v0.4.16", "ChatGPT.app");
  const sky = path.join(home, "skydive", "Skydive.app");
  const running = async target => {
    const {stdout} = await eO4("/bin/ps", ["-axo", "comm="], {maxBuffer:4194304});
    return stdout.split("\n").some(line => line.trim() ===
      path.join(target, "Contents/MacOS", path.basename(target, ".app")));
  };
  const verify = (target, id) => eO4("/usr/bin/codesign", ["--verify", "--strict",
    '-R=anchor apple generic and identifier "' + id + '" and certificate leaf[subject.OU] = "2DC432GLL2"', target]);
  const open = args => eO4("/usr/bin/open", args, {timeout:15000});
  async function launch() {
    if (app.freedomSkydivePending) return;
    app.freedomSkydivePending = true;
    try {
      if (!fs.existsSync(path.join(home, "auth.json"))) {
        await tk.dialog.showMessageBox({type:"info",message:"请先在 ~/.codex-skydive 独立配置中登录 ChatGPT。"});
        return;
      }
      if (!await running(sky)) {
        await verify(stock, "com.openai.codex");
        if (!await running(stock)) {
          const proxy = app.commandLine.getSwitchValue("proxy-server");
          const args = ["-n", "-g", "-j", "--env", "CODEX_HOME="+home,
            "--env", "CODEX_ELECTRON_USER_DATA_PATH="+data, stock, "--args", "--user-data-dir="+data];
          if (proxy) args.push("--proxy-server="+proxy);
          await open(args);
          for (let i=0;i<25 && !await running(sky);i++)
            await new Promise(resolve => setTimeout(resolve, 1000));
        }
        if (!await running(sky)) {
          // Setup and account permission prompts must stay in the signed desktop.
          if (!await running(stock)) throw Error("Host unavailable");
          await open(["-a",stock,"codex://settings/native-companion"]);
          return;
        }
      }
      await verify(sky, "com.openai.sky.dive");
      await open([sky]);
    } catch {
      await tk.dialog.showMessageBox({type:"warning",message:"未能打开 Skydive。请检查官方原版备份、独立账号登录及系统权限。"});
    } finally { app.freedomSkydivePending = false; }
  }
  return {host:app.getPath("userData")===data, launch};
}
