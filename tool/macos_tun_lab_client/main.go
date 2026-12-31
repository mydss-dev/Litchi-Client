//go:build darwin

// Disposable CI fixture only. The production installed client is the Rust app.
package main
import (
    "bufio"
    "encoding/json"
    "fmt"
    "io"
    "net"
    "os"
    "os/exec"
    "path/filepath"
    "strconv"
    "time"
)
const core="/Library/Application Support/Litchi Preview.app/Contents/Resources/litchi-core"
func freePort() int {l,e:=net.Listen("tcp","127.0.0.1:0");check(e);defer l.Close();return l.Addr().(*net.TCPAddr).Port}
func check(e error){if e!=nil{panic(e)}}
func call(c net.Conn,r *bufio.Reader,action string,port int)string{
    check(c.SetDeadline(time.Now().Add(12*time.Second)))
    req:=map[string]any{"action":action};if port!=0{req["main_proxy_port"]=port}
    check(json.NewEncoder(c).Encode(req))
    raw,e:=r.ReadBytes('\n');check(e)
    var status map[string]string;check(json.Unmarshal(raw,&status))
    return status["state"]
}
func main(){
    if os.Getenv("GITHUB_ACTIONS")!="true"||os.Geteuid()==0{panic("disposable non-root runner only")}
    if len(os.Args)!=2{panic("usage: fixture stop|abandon")}
    temp,e:=os.MkdirTemp("","litchi-macos-tun-lab");check(e);defer os.RemoveAll(temp)
    port,control:=freePort(),freePort()
    // Minimal core only for IPC child identity and actual route activation;
    // the preceding data-plane test independently proves forwarding bytes.
    config:=map[string]any{
        "inbounds":[]any{map[string]any{"type":"mixed","tag":"mixed","listen":"127.0.0.1","listen_port":port}},
        "outbounds":[]any{map[string]any{"type":"direct","tag":"direct"}},
        "route":map[string]any{"auto_detect_interface":true,"final":"direct"},
    }
    b,e:=json.Marshal(config);check(e)
    path:=filepath.Join(temp,"fixture.json");check(os.WriteFile(path,b,0600))
    cmd:=exec.Command(core,"run","--config",path,"--working-directory",temp,"--control-port",strconv.Itoa(control),"--token","synthetic-tun-lab-token","--parent-pid",strconv.Itoa(os.Getpid()))
    cmd.Stderr=os.Stderr;check(cmd.Start());defer func(){_=cmd.Process.Kill();_=cmd.Wait()}()
    deadline:=time.Now().Add(6*time.Second)
    for {
        c,e:=net.DialTimeout("tcp",fmt.Sprintf("127.0.0.1:%d",port),100*time.Millisecond);if e==nil{c.Close();break}
        if time.Now().After(deadline){panic("main core not ready")};time.Sleep(100*time.Millisecond)
    }
    c,e:=net.Dial("unix","/Library/Litchi Preview Runtime/tun.sock");check(e);defer c.Close()
    r:=bufio.NewReader(c)
    if call(c,r,"start",port)!="running"||call(c,r,"status",0)!="running"{panic("authenticated TUN start/status failed")}
    if os.Args[1]=="abandon"{os.Exit(0)}
    if call(c,r,"stop",0)!="stopped"{panic("authenticated TUN stop failed")}
    check(c.SetReadDeadline(time.Now().Add(3*time.Second)));_,e=r.ReadByte();if e!=io.EOF{panic("helper did not confirm teardown and close session")}
}
