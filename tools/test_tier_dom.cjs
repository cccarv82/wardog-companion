/* Runs in a separate headless browser. Never opens or controls the desktop. */
const {spawn}=require('node:child_process');
const fs=require('node:fs');
const path=require('node:path');
const assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const browser=process.argv[2],artifact=path.resolve(process.argv[3]);
const port=9339,profile=path.resolve('.local/tier-headless-profile');
const processHandle=spawn(browser,['--headless=new','--disable-gpu','--no-first-run',`--remote-debugging-port=${port}`,`--user-data-dir=${profile}`,pathToFileURL(artifact).href],{windowsHide:true,stdio:'ignore'});
let socket,nextId=0;const pending=new Map();
const delay=ms=>new Promise(resolve=>setTimeout(resolve,ms));
async function call(method,params={}){const id=++nextId;return new Promise((resolve,reject)=>{pending.set(id,{resolve,reject});socket.send(JSON.stringify({id,method,params}));});}
async function evaluate(expression){const response=await call('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true});if(response.exceptionDetails)throw new Error(JSON.stringify(response.exceptionDetails));return response.result.value;}
(async()=>{
 try{
  let target;
  for(let attempt=0;attempt<100;attempt++){try{const targets=await(await fetch(`http://127.0.0.1:${port}/json/list`)).json();target=targets.find(t=>t.url===pathToFileURL(artifact).href);if(target)break;}catch{}await delay(100);}
  if(!target)throw new Error('Headless browser did not expose the artifact');
  socket=new WebSocket(target.webSocketDebuggerUrl);socket.addEventListener('message',event=>{const message=JSON.parse(event.data);if(message.id&&pending.has(message.id)){const waiter=pending.get(message.id);pending.delete(message.id);message.error?waiter.reject(new Error(JSON.stringify(message.error))):waiter.resolve(message.result);}});
  await new Promise((resolve,reject)=>{socket.addEventListener('open',resolve,{once:true});socket.addEventListener('error',reject,{once:true});});
  await call('Page.enable');
  for(let attempt=0;attempt<50;attempt++){if(await evaluate("document.readyState==='complete'&&document.querySelector('#board .weapon')!==null"))break;await delay(100);}
  const tested=await evaluate(`(()=>{let count=0;const reach=document.getElementById('reach'),classes=document.getElementById('classes');for(const range of ['Close','Medium','Long'])for(const option of classes.options)for(const built of [false,true]){reach.value=range;reach.dispatchEvent(new Event('change'));classes.value=option.value;classes.dispatchEvent(new Event('change'));document.getElementById(built?'built':'base').click();if(!document.querySelector('#selected h2'))throw new Error('No selection '+range+' '+option.value);if(document.body.textContent.includes('NaN'))throw new Error('Non-finite output');count++;}return count})()`);
  assert(tested>=60);
  assert(await evaluate(`(()=>{document.getElementById('classes').value='All classes';document.getElementById('classes').dispatchEvent(new Event('change'));document.getElementById('base').click();for(let i=0;i<3;i++){const input=document.getElementById('weight-'+i);input.value=0;input.dispatchEvent(new Event('input'));}return document.getElementById('notice').textContent.includes('Set a weight')})()`));
  assert(await evaluate(`(()=>{document.getElementById('reset').click();const input=document.querySelector('.price-edit input');input.value='123.45';document.querySelector('.price-edit').dispatchEvent(new Event('submit',{cancelable:true}));return document.getElementById('selected').textContent.includes('My price')})()`));
  await call('Page.reload');await delay(400);
  assert(await evaluate("document.getElementById('selected').textContent.includes('My price')"));
  for(const width of [1280,390]){await call('Emulation.setDeviceMetricsOverride',{width,height:900,deviceScaleFactor:1,mobile:width<500});await delay(100);assert(await evaluate('document.documentElement.scrollWidth<=innerWidth'),`Horizontal overflow at ${width}px`);const shot=await call('Page.captureScreenshot',{format:'png'});fs.writeFileSync(path.resolve(`.local/tier-browser-${width}.png`),Buffer.from(shot.data,'base64'));}
  await evaluate("localStorage.clear();location.reload()");
  console.log(`PASS: ${tested} range/class/setup DOM scenarios, zero weights, custom-price persistence and 1280/390px layout`);
 }finally{if(socket?.readyState===WebSocket.OPEN){try{await call('Browser.close');}catch{}socket.close();}else processHandle.kill();}
})().catch(error=>{console.error(error);process.exitCode=1;});
