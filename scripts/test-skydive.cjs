const assert = require("node:assert/strict");
const path = require("node:path");
const vm = require("node:vm");
const source = require("node:fs").readFileSync(path.join(__dirname, "../src/skydive.js"), "utf8");
const home = "/test/.codex-skydive";
const sky = home+"/skydive/Skydive.app";
const stock = "/Applications/.freedom-codex-ChatGPT/26.1212.41730-42668-v0.4.16/ChatGPT.app";
async function test({auth=true, active=false, denied=false, auto=false, warm=false}={}) {
  const events=[], errors=[];
  const app={getPath:k=>({home:"/test",userData:"/work",exe:"/Applications/ChatGPT.app/Contents/MacOS/ChatGPT"})[k],
    commandLine:{getSwitchValue:()=>"http://localhost:1080"}};
  const context={tk:{app,dialog:{showMessageBox:({message})=>errors.push(message)}},
    rS:{existsSync:p=>auth && p===home+"/auth.json"},tv:()=>path,setTimeout:f=>f(),
    eO4:async (cmd,args)=>{
      if(cmd==="/bin/ps")return {stdout:[active?sky+"/Contents/MacOS/Skydive":"",warm?stock+"/Contents/MacOS/ChatGPT":""].join("\n")};
      if(cmd==="/usr/bin/codesign"){
        events.push(["verify",args.at(-1)]);
        if(denied)throw Error("invalid signature");
      }else{
        assert.equal(cmd,"/usr/bin/open");
        events.push(args);
        if(args.includes("-n")){warm=true;active=auto;}
      }
    }};
  const menu=vm.runInNewContext(source+"\nfreedomSkydive()",context);
  await Promise.all([menu.launch(),menu.launch()]);
  assert.equal(app.freedomSkydivePending,false);
  return {events:JSON.parse(JSON.stringify(events)),errors};
}
(async()=>{
  assert.equal((await test({auth:false})).errors.length,1);
  assert.deepEqual((await test({active:true})).events,[["verify",sky],[sky]]);
  assert.deepEqual((await test({denied:true})).events,[["verify",stock]]);
  assert.deepEqual((await test({active:true,denied:true})).events,[["verify",sky]]);
  const result=await test({auto:true});
  assert.equal(result.errors.length,0);
  assert.deepEqual(result.events[0],["verify",stock]);
  assert.ok(result.events[1].includes("CODEX_HOME="+home));
  assert.ok(result.events[1].includes("--user-data-dir="+home+"/desktop"));
  assert.ok(result.events[1].includes("--proxy-server=http://localhost:1080"));
  assert.deepEqual(result.events.slice(2),[["verify",sky],[sky]]);
  assert.deepEqual((await test({warm:true})).events,[["verify",stock],["-a",stock,"codex://settings/native-companion"]]);
  console.log("Skydive launch and profile isolation checks passed");
})();
