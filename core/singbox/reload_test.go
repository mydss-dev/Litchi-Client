package main

import (
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"net/url"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.com/miekg/dns"
)

// Real resolver fixtures on ephemeral ports. This verifies data-plane behavior,
// not just the config response or a stored configuration field.
func TestReloadChangesActualDNSResolution(t *testing.T) {
	dnsFixture := func(answer bool) (int, *atomic.Int64) {
		hits := new(atomic.Int64)
		packet, err := net.ListenPacket("udp", "127.0.0.1:0")
		if err != nil {
			t.Fatal(err)
		}
		port := packet.LocalAddr().(*net.UDPAddr).Port
		server := &dns.Server{
			PacketConn: packet,
			Handler: dns.HandlerFunc(func(w dns.ResponseWriter, request *dns.Msg) {
				hits.Add(1)
				reply := new(dns.Msg)
				reply.SetReply(request)
				if !answer {
					reply.Rcode = dns.RcodeNameError
				} else if len(request.Question) == 1 && request.Question[0].Qtype == dns.TypeA {
					reply.Answer = []dns.RR{&dns.A{
						Hdr: dns.RR_Header{Name: request.Question[0].Name, Rrtype: dns.TypeA, Class: dns.ClassINET, Ttl: 60},
						A:   net.IPv4(127, 0, 0, 1),
					}}
				}
				_ = w.WriteMsg(reply)
			}),
		}
		go func() { _ = server.ActivateAndServe() }()
		t.Cleanup(func() { _ = server.Shutdown(); _ = packet.Close() })
		return port, hits
	}
	a, hitsA := dnsFixture(true)
	b, hitsB := dnsFixture(false)
	target := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		_, _ = w.Write([]byte("verified-resolver"))
	}))
	defer target.Close()
	targetURL, _ := url.Parse(target.URL)
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	port := listener.Addr().(*net.TCPAddr).Port
	_ = listener.Close()
	config := func(dnsPort int) string {
		return fmt.Sprintf(`{
			"dns":{"servers":[{"type":"udp","tag":"actual","server":"127.0.0.1","server_port":%d}],"final":"actual","strategy":"ipv4_only"},
			"inbounds":[{"type":"mixed","listen":"127.0.0.1","listen_port":%d}],
			"outbounds":[{"type":"direct","tag":"direct"}],
			"route":{"default_domain_resolver":{"server":"actual","strategy":"ipv4_only"},"final":"direct"}
		}`, dnsPort, port)
	}
	var c nativeCore
	dir := t.TempDir()
	if err := c.start(config(a), dir); err != nil {
		t.Fatal(err)
	}
	defer c.stop()
	proxyURL, _ := url.Parse(fmt.Sprintf("http://127.0.0.1:%d", port))
	client := &http.Client{
		Transport: &http.Transport{Proxy: http.ProxyURL(proxyURL), DisableKeepAlives: true},
		Timeout:   5 * time.Second,
	}
	request := func() (string, error) {
		res, err := client.Get("http://litchi-reload.invalid:" + targetURL.Port())
		if err != nil {
			return "", err
		}
		defer res.Body.Close()
		body, err := io.ReadAll(res.Body)
		if err != nil {
			return "", err
		}
		if res.StatusCode != http.StatusOK {
			return "", fmt.Errorf("HTTP %d", res.StatusCode)
		}
		return string(body), nil
	}
	if body, err := request(); err != nil || body != "verified-resolver" {
		t.Fatalf("initial DNS A: %q %v", body, err)
	}
	// A malformed request must be rejected before stopping the live instance.
	if err := c.reload("{", dir); err == nil || !c.isRunning() {
		t.Fatal("malformed reload did not preserve the existing box")
	}
	if body, err := request(); err != nil || body != "verified-resolver" {
		t.Fatalf("after invalid configuration: %q %v", body, err)
	}
	if err := c.reload(config(b), dir); err != nil {
		t.Fatal(err)
	}
	if body, err := request(); err == nil {
		t.Fatalf("NXDOMAIN resolver not applied: %q", body)
	}
	if hitsB.Load() == 0 {
		t.Fatal("reloaded DNS B did not receive the query")
	}
	beforeA := hitsA.Load()
	if err := c.reload(config(a), dir); err != nil {
		t.Fatal(err)
	}
	if body, err := request(); err != nil || body != "verified-resolver" {
		t.Fatalf("reloaded DNS A: %q %v", body, err)
	}
	if hitsA.Load() <= beforeA {
		t.Fatal("reloaded DNS A did not receive the query")
	}
	// The old physical DNS profile used detour:direct. The pinned version
	// rejects an empty direct outbound during actual DNS stage Start, not
	// during JSON parsing. Prove that exact failure, then restore the real
	// corrected profile and verify a fresh DNS lookup.
	bad := strings.Replace(config(a), `"tag":"actual","server"`, `"tag":"actual","detour":"direct","server"`, 1)
	if bad == config(a) {
		t.Fatal("invalid regression fixture did not change")
	}
	err = c.reload(bad, dir)
	if err == nil || !strings.Contains(err.Error(), "detour to an empty direct outbound makes no sense") {
		t.Fatalf("expected pinned direct detour rejection, got %v", err)
	}
	if c.isRunning() {
		t.Fatal("failed replacement incorrectly reported running")
	}
	if err := c.start(config(a), dir); err != nil {
		t.Fatal(err)
	}
	if body, err := request(); err != nil || body != "verified-resolver" {
		t.Fatalf("corrected physical DNS config: %q %v", body, err)
	}
}
