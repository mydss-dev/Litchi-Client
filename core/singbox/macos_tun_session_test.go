//go:build darwin

package main

import (
    "bufio"
    "encoding/json"
    "io"
    "net"
    "os"
    "time"
    "strings"
    "testing"
)
func TestMacTunStrictControlRequest(t *testing.T){
    for _, input:=range []string{
        "{\"action\":\"start\",\"main_proxy_port\":7890,\"config\":\"arbitrary\"}\n",
        "{\"action\":\"stop\",\"main_proxy_port\":7890}\n",
        "{\"action\":\"shell\"}\n",
        strings.Repeat("a",1100)+"\n",
        "{\"action\":\"status\"}{}\n",
    }{
        if _,err:=macReadRequest(bufio.NewReaderSize(strings.NewReader(input),1024));err==nil{
            t.Fatal("untrusted control request accepted")
        }
    }
    if req,err:=macReadRequest(bufio.NewReaderSize(strings.NewReader("{\"action\":\"start\",\"main_proxy_port\":7890}\n"),1024));err!=nil||req.MainProxyPort!=7890{
        t.Fatal("valid bounded control request rejected")
    }
}
func TestMacTunFixedDualStackConfig(t *testing.T){
    for _,p:=range []int{0,-1,65536}{if _,err:=macTunConfig(p);err==nil{t.Fatal("invalid port accepted")}}
    raw,err:=macTunConfig(7890);if err!=nil{t.Fatal(err)}
    var cfg map[string]any
    if json.Unmarshal([]byte(raw),&cfg)!=nil{t.Fatal("invalid config JSON")}
    tcfg:=cfg["inbounds"].([]any)[0].(map[string]any)
    addrs:=tcfg["address"].([]any)
    if len(addrs)!=2||addrs[0]!=macTunBridgeAddress||addrs[1]!=macTunBridgeAddressV6||tcfg["auto_route"]!=true{
        t.Fatal("expected dual-stack TUN config")
    }
    route:=cfg["route"].(map[string]any)
    pathRule:=route["rules"].([]any)[0].(map[string]any)
    if pathRule["process_path"].([]any)[0]!=macTunMainPath || pathRule["outbound"]!="direct" {
        t.Fatal("fixed installed main-core exemption required")
    }
    for _, rule := range route["rules"].([]any) { if rule.(map[string]any)["ip_is_private"] != nil { t.Fatal("helper must not override main-core mode for private destinations") } }
    if cfg["experimental"]!=nil{t.Fatal("privileged helper may not expose other API")}
}

// Real TUN creation/route acceptance only on disposable elevated macOS CI.
// This does not assert user consent or publish a privileged helper package.
func TestMacTunBridgeRoutesActual(t *testing.T){
    if os.Getenv("LITCHI_MAC_TUN_LAB")!="1" || os.Getenv("GITHUB_ACTIONS")!="true" || os.Geteuid()!=0{
        t.Skip("requires isolated elevated macOS runner")
    }
    if _,err:=macTunInterface(false);err==nil{t.Fatal("unexpected existing fixture tunnel")}
    // Local SOCKS listener stays available; no external DNS names or remote
    // credentials. Traffic is addressed only to documentation ranges.
    l,err:=net.Listen("tcp","127.0.0.1:0");if err!=nil{t.Fatal(err)}
    defer l.Close()
    received:=make(chan bool,1)
    go func(){
      for {
        c,err:=l.Accept();if err!=nil{return}
        go func(c net.Conn){
        defer c.Close()
        c.SetDeadline(time.Now().Add(7*time.Second))
        b:=make([]byte,2);if _,err:=io.ReadFull(c,b);err!=nil||b[0]!=5{return}
        methods:=make([]byte,int(b[1]));if _,err:=io.ReadFull(c,methods);err!=nil{return}
        if _,err:=c.Write([]byte{5,0});err!=nil{return}
        header:=make([]byte,4);if _,err:=io.ReadFull(c,header);err!=nil||header[0]!=5||header[1]!=1{return}
        var n int; switch header[3]{case 1:n=4;case 4:n=16;default:return}
        addr:=make([]byte,n+2);if _,err:=io.ReadFull(c,addr);err!=nil{return}
        if !net.IP(addr[:n]).Equal(net.ParseIP("203.0.113.44")) || addr[n]!=0 || addr[n+1]!=80{return}
        if _,err:=c.Write([]byte{5,0,0,1,127,0,0,1,0,0});err!=nil{return}
        payload:=make([]byte,4);if _,err:=io.ReadFull(c,payload);err!=nil||string(payload)!="PING"{return}
        if _,err:=c.Write([]byte("PONG"));err==nil{
            select{case received<-true:default:}
        }
        }(c)
      }
    }()
    conf,err:=macTunConfig(l.Addr().(*net.TCPAddr).Port);if err!=nil{t.Fatal(err)}
    // Production fixed exemption is not necessary for this synthetic local
    // test, and all other route fields remain identical.
    var core nativeCore
    if err=core.start(conf,"");err!=nil{t.Fatal("actual TUN start:",err)}
    defer core.stop()
    name:=""
    deadline:=time.Now().Add(8*time.Second)
    for time.Now().Before(deadline){
        name,err=macTunInterface(true)
        if err==nil&&macRoutesReady(name){break}
        time.Sleep(200*time.Millisecond)
    }
    if name==""||!macRoutesReady(name){t.Fatal("actual IPv4/IPv6 route ownership not verified")}
    c,err:=net.DialTimeout("tcp","203.0.113.44:80",5*time.Second);if err!=nil{t.Fatal("physical connection did not traverse TUN:",err)}
    c.SetDeadline(time.Now().Add(5*time.Second))
    _,err=c.Write([]byte("PING"));if err!=nil{c.Close();t.Fatal(err)}
    payload:=make([]byte,4);_,err=io.ReadFull(c,payload);c.Close()
    if err!=nil||string(payload)!="PONG"{t.Fatal("actual TUN forwarded data mismatch")}
    select{case <-received:case <-time.After(time.Second):t.Fatal("no SOCKS forwarded bytes")}
    if err=core.stop();err!=nil{t.Fatal("actual TUN stop:",err)}
    deadline=time.Now().Add(6*time.Second)
    for time.Now().Before(deadline){
        if _,err:=net.InterfaceByName(name);err!=nil{break};time.Sleep(200*time.Millisecond)
    }
    if _,err:=net.InterfaceByName(name);err==nil{t.Fatal("TUN still present after stop")}
}
