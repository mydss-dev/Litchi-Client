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
const env = { BUILD_GITHUB_TOKEN: 'server-only-token', BUILD_REPOSITORY: 'owner/repo' }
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
    globalThis.fetch = async url => url.includes('/artifacts') ? Response.json({artifacts:[{id:7,name:'console-windows-' + input.requestId,expired:false,size_in_bytes:100}]}) : Response.json({workflow_runs:[{id:9,display_title:'console:' + input.requestId,status:'completed',conclusion:'success'}]})
    const state=await (await handleBuild(req('/api/builds/' + input.requestId),env,()=>{})).json()
    assert.equal(state.conclusion,'success'); assert.equal(state.artifacts[0].platform,'windows')
    assert.equal((await handleBuild(req('/api/builds',{method:'POST',body:JSON.stringify(input)}),env,()=>{})).status,202)
    assert.equal(dispatches,1)
  } finally { globalThis.fetch=original }
})
test('does not dispatch when config verification fails', async () => {
  const response=await handleBuild(req('/api/builds',{method:'POST',body:JSON.stringify({requestId:'12345678-1234-1234-1234-123456789abc',configUrl:'https://cdn.example/config.json',publicKey:'A'.repeat(43),expectedPayload:'e30',platforms:['android']})}),env,async()=>{throw new Error('signature mismatch')})
  assert.equal(response.status,400)
})
