import test from 'node:test'
import assert from 'node:assert/strict'
import { handleBuild } from './public/build-api.js'
import https from 'node:https'
import { EventEmitter } from 'node:events'
import { Readable } from 'node:stream'
import { readPublicFile } from './file-check.mjs'
test('pinned HTTPS lookup supports single and all-address Node callbacks', async () => {
  const original = https.get
  let checked = 0
  https.get = (_url, options, onResponse) => {
    for (const all of [false, true]) {
      options.lookup('example.test', { all }, (error, address, family) => {
        assert.equal(error, null)
        if (all) assert.deepEqual(address, [{ address: '1.1.1.1', family: 4 }])
        else { assert.equal(address, '1.1.1.1'); assert.equal(family, 4) }
        checked++
      })
    }
    const response = Readable.from([Buffer.from('{}')])
    response.statusCode = 200
    queueMicrotask(() => onResponse(response))
    return new EventEmitter()
  }
  try {
    assert.equal(await readPublicFile('https://1.1.1.1/config.json', AbortSignal.timeout(1000)), '{}')
    assert.equal(checked, 2)
  } finally { https.get = original }
})
const env = { BUILD_GITHUB_TOKEN: 'server-only-token', BUILD_REPOSITORY: 'owner/repo', R2_PUBLIC_BASE_URL: 'https://pub-test.r2.dev' }
const req = (path, options = {}) => new Request('https://console.example' + path, options)
test('fails closed when credentials missing', async () => assert.equal((await handleBuild(req('/api/builds'), {}, () => {})).status, 503))
test('rejects foreign origin', async () => {
  assert.equal((await handleBuild(req('/api/builds', { headers: { Origin: 'https://other.example' } }), env, () => {})).status, 403)
})
test('accepts status queries without an access token while keeping GitHub credentials server-side', async () => {
  const original = globalThis.fetch
  globalThis.fetch = async (_url, options) => {
    assert.equal(options.headers.Authorization, 'Bearer server-only-token')
    return Response.json({ workflow_runs: [] })
  }
  try {
    const response = await handleBuild(req('/api/builds/12345678-1234-1234-1234-123456789abc'), env, () => {})
    assert.equal(response.status, 200)
    assert.deepEqual(await response.json(), { status: 'pending', conclusion: null, artifacts: [] })
  } finally { globalThis.fetch = original }
})
test('rejects private keys in request', async () => {
  const response = await handleBuild(req('/api/builds', { method: 'POST', body: JSON.stringify({ privateKey: 'never-send' }) }), env, () => {})
  assert.equal(response.status, 400)
  assert.match((await response.json()).message, /私钥/)
})
test('dispatches verified config only, deduplicates and returns real artifact state', async () => {
  const original = globalThis.fetch
  const input = { requestId: '12345678-1234-1234-1234-123456789abc', configUrl: 'https://cdn.example/config.json', publicKey: 'A'.repeat(43), expectedPayload: Buffer.from(JSON.stringify({app_name:'Client',config_version:1})).toString('base64url'), platforms: ['windows'] }
  let verified = false, dispatches = 0
  globalThis.fetch = async (url, options) => {
    assert.equal(options.headers.Authorization, 'Bearer server-only-token')
    if (url.endsWith('/dispatches')) { dispatches++; const body = JSON.parse(options.body); assert.equal(body.inputs.public_key, input.publicKey); assert.equal(body.inputs.config_url, input.configUrl); return new Response(null, {status:204}) }
    return Response.json({workflow_runs:[]})
  }
  try {
    assert.equal((await handleBuild(req('/api/builds',{method:'POST',body:JSON.stringify(input)}),env,async () => {verified=true})).status,202)
    assert.equal(verified,true); assert.equal(dispatches,1)
    globalThis.fetch = async (url, options) => {
      if (url.startsWith(env.R2_PUBLIC_BASE_URL)) {
        assert.equal(options.headers, undefined, 'GitHub credentials must never reach R2')
        return Response.json({request_id:input.requestId,platform:'windows',version:'1.2.3',packages:[{filename:'星云 Cloud-1.2.3.exe',size:100,sha256:'a'.repeat(64),url:'https://untrusted.example/ignored'}]})
      }
      if (url.includes('/jobs?')) return Response.json({jobs:[{name:'package (windows)',status:'completed',conclusion:'success',steps:[{name:'Upload verified packages to R2',conclusion:'success'}]},{name:'package (macos)',status:'completed',conclusion:'failure',steps:[]}]})
      return Response.json({workflow_runs:[{id:9,display_title:'console:' + input.requestId,status:'completed',conclusion:'failure'}]})
    }
    const state=await (await handleBuild(req('/api/builds/' + input.requestId),env,()=>{})).json()
    assert.equal(state.conclusion,'failure'); assert.equal(state.artifacts[0].platform,'windows')
    assert.equal(state.artifacts[0].url, `${env.R2_PUBLIC_BASE_URL}/console/${input.requestId}/windows/${encodeURIComponent('星云 Cloud-1.2.3.exe')}`)
    assert.equal(state.artifacts[0].version,'1.2.3')
    assert.equal(state.platforms[1].phase,'failed')
    assert.equal((await handleBuild(req(`/api/builds/${input.requestId}/artifacts/7`),env,()=>{})).status,410)
    assert.equal((await handleBuild(req('/api/builds',{method:'POST',body:JSON.stringify(input)}),env,()=>{})).status,202)
    assert.equal(dispatches,1)
  } finally { globalThis.fetch=original }
})
test('temporary packages expire without entering endless verification; legacy packages remain unchanged', async () => {
  const original = globalThis.fetch
  const id = '12345678-1234-1234-1234-123456789abc'
  let expired = false, missing = false
  globalThis.fetch = async url => {
    if (url.startsWith(env.R2_PUBLIC_BASE_URL)) {
      if (missing) return new Response('', {status:404})
      return Response.json({request_id:id,platform:'windows',version:'1.2.3',packages:[{filename:'星云 Cloud-1.2.3.exe',size:100,sha256:'a'.repeat(64),expires_at:new Date(Date.now() + (expired ? -1000 : 60000)).toISOString()}]})
    }
    if (url.includes('/jobs?')) return Response.json({jobs:[{name:'package (windows)',status:'completed',conclusion:'success',steps:[{name:'Upload temporary packages to R2 (3 days)',conclusion:'success',completed_at:new Date(Date.now()-4*86400000).toISOString()}]}]})
    return Response.json({workflow_runs:[{id:9,display_title:'console:'+id,status:'completed',conclusion:'success'}]})
  }
  try {
    let state = await (await handleBuild(req('/api/builds/'+id),env,()=>{})).json()
    assert.equal(state.platforms[0].phase,'ready')
    assert.match(state.artifacts[0].url,/\/console-temp\//)
    assert.ok(state.artifacts[0].expiresAt)
    expired = true
    state = await (await handleBuild(req('/api/builds/'+id),env,()=>{})).json()
    assert.equal(state.platforms[0].phase,'expired'); assert.equal(state.artifacts.length,0)
    missing = true
    state = await (await handleBuild(req('/api/builds/'+id),env,()=>{})).json()
    assert.equal(state.platforms[0].phase,'expired'); assert.equal(state.artifacts.length,0)
  } finally { globalThis.fetch = original }
})
test('requires configured R2 before dispatch', async () => {
  const response = await handleBuild(req('/api/builds',{method:'POST',body:'{}'}),{...env,R2_PUBLIC_BASE_URL:''},()=>{})
  assert.equal(response.status,503)
})
test('does not expose downloads when uploaded manifest is unavailable', async () => {
  const original = globalThis.fetch
  globalThis.fetch = async url => url.startsWith(env.R2_PUBLIC_BASE_URL) ? new Response('',{status:404}) : url.includes('/jobs?') ? Response.json({jobs:[{name:'package (windows)',status:'completed',conclusion:'success',steps:[{name:'Upload verified packages to R2',conclusion:'success'}]}]}) : Response.json({workflow_runs:[{id:1,display_title:'console:12345678-1234-1234-1234-123456789abc',status:'completed',conclusion:'success'}]})
  try {
    const state = await (await handleBuild(req('/api/builds/12345678-1234-1234-1234-123456789abc'),env,()=>{})).json()
    assert.deepEqual(state.artifacts,[])
    assert.equal(state.platforms[0].phase,'verifying')
  } finally { globalThis.fetch = original }
})
test('white-label filenames preserve Unicode while rejecting paths and header injection', async () => {
  const original = globalThis.fetch
  const id = '12345678-1234-1234-1234-123456789abc'
  let filename = '星云 Cloud-1.2.3.exe'
  globalThis.fetch = async url => url.startsWith(env.R2_PUBLIC_BASE_URL)
    ? Response.json({request_id:id,platform:'windows',version:'1.2.3',packages:[{filename,size:100,sha256:'a'.repeat(64)}]})
    : url.includes('/jobs?')
      ? Response.json({jobs:[{name:'package (windows)',status:'completed',conclusion:'success',steps:[{name:'Upload verified packages to R2',conclusion:'success'}]}]})
      : Response.json({workflow_runs:[{id:1,display_title:'console:'+id,status:'completed',conclusion:'success'}]})
  try {
    const state = await (await handleBuild(req('/api/builds/'+id),env,()=>{})).json()
    assert.equal(state.artifacts[0].name,filename)
    for (const invalid of ['../other.exe', 'a/b.exe', 'a\\b.exe', '.hidden.exe', 'a\r\nb.exe', 'a%2Fb.exe']) {
      filename = invalid
      const rejected = await (await handleBuild(req('/api/builds/'+id),env,()=>{})).json()
      assert.deepEqual(rejected.artifacts,[],invalid)
    }
  } finally { globalThis.fetch = original }
})
test('retry targets the original job, preserves its run and deduplicates accepted attempts', async () => {
  const original = globalThis.fetch
  const id = '12345678-1234-1234-1234-123456789abc'
  let attempt = 1, dispatched = 0, action = '', conclusion = 'failure', completed = new Date().toISOString()
  globalThis.fetch = async (url, options) => {
    if (options.method === 'POST') { dispatched++; action = url; return new Response(null,{status:201}) }
    if (url.includes('/jobs?')) return Response.json({jobs:[{id:42,name:'package (android)',status:'completed',conclusion,steps:[{name:'Upload temporary packages to R2 (3 days)',completed_at:completed}]}]})
    return Response.json({workflow_runs:[{id:9,display_title:'console:'+id,status:'completed',run_attempt:attempt,head_sha:'a'.repeat(40)}]})
  }
  const retry = body => handleBuild(req(`/api/builds/${id}/retry`,{method:'POST',body:JSON.stringify(body)}),env,()=>{throw new Error('retry must use original workflow inputs')})
  try {
    assert.equal((await retry({attempt:1,platform:'android'})).status,202)
    assert.match(action,/\/actions\/jobs\/42\/rerun$/)
    attempt = 2
    assert.equal((await retry({attempt:1,platform:'android'})).status,202)
    assert.equal(dispatched,1)
    assert.equal((await retry({attempt:2})).status,202)
    assert.match(action,/\/actions\/runs\/9\/rerun-failed-jobs$/)
    conclusion = 'success'
    assert.equal((await retry({attempt:2,platform:'android'})).status,400)
    completed = new Date(Date.now()-4*86400000).toISOString()
    assert.equal((await retry({attempt:2,platform:'android'})).status,202)
    assert.equal((await retry({attempt:2,platform:'windows'})).status,400)
    assert.equal((await retry({attempt:2,sourceCommit:'untrusted'})).status,400)
  } finally { globalThis.fetch = original }
})
test('status combines successful platforms from earlier attempts with the newest retried job', async () => {
  const original = globalThis.fetch
  const id = '12345678-1234-1234-1234-123456789abc'
  globalThis.fetch = async url => {
    if (url.startsWith(env.R2_PUBLIC_BASE_URL)) {
      const platform = url.includes('/windows/') ? 'windows' : 'android'
      return Response.json({request_id:id,platform,version:'1.2.3',packages:[{filename:platform+'.'+(platform==='windows'?'exe':'apk'),size:100,sha256:'a'.repeat(64),expires_at:new Date(Date.now()+60000).toISOString()}]})
    }
    if (url.includes('/jobs?')) return Response.json({jobs:[{id:1,name:'package (windows)',status:'completed',conclusion:'success',steps:[{name:'Upload temporary packages to R2 (3 days)',conclusion:'success'}]},{id:2,name:'package (android)',status:'completed',conclusion:'failure',steps:[]},{id:3,name:'package (android)',status:'completed',conclusion:'success',steps:[{name:'Upload temporary packages to R2 (3 days)',conclusion:'success'}]}]})
    return Response.json({workflow_runs:[{id:9,display_title:'console:'+id,status:'completed',conclusion:'success',run_attempt:2}]})
  }
  try {
    const state = await (await handleBuild(req('/api/builds/'+id),env,()=>{})).json()
    assert.equal(state.attempt,2)
    assert.equal(state.platforms.length,2)
    assert.deepEqual(state.artifacts.map(a=>a.platform),['windows','android'])
    assert.ok(state.platforms.every(p=>p.phase==='ready'))
  } finally { globalThis.fetch = original }
})
test('does not dispatch when config verification fails', async () => {
  const response=await handleBuild(req('/api/builds',{method:'POST',body:JSON.stringify({requestId:'12345678-1234-1234-1234-123456789abc',configUrl:'https://cdn.example/config.json',publicKey:'A'.repeat(43),expectedPayload:'e30',platforms:['android']})}),env,async()=>{throw new Error('signature mismatch')})
  assert.equal(response.status,400)
})
