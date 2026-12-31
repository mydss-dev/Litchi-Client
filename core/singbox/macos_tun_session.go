//go:build darwin

package main

/*
#include <libproc.h>
#include <sys/types.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>
#include <sys/proc_info.h>
int litchi_peer_pid(int fd) {
    pid_t pid = 0;
    socklen_t length = sizeof(pid);
    if (getsockopt(fd, SOL_LOCAL, LOCAL_PEERPID, &pid, &length) || length != sizeof(pid)) return -1;
    return (int)pid;
}
int litchi_process_parent(int pid) {
    struct proc_bsdinfo info;
    if (proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, &info, sizeof(info)) != sizeof(info)) return -1;
    return (int)info.pbi_ppid;
}
int litchi_process_path(int pid, char *path, int cap) {
    return proc_pidpath(pid, path, cap);
}
*/
import "C"

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/netip"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
	"unsafe"

	"golang.org/x/sys/unix"
)

const macTunBridgeAddress = "172.19.0.1/30"
const macTunBridgeAddressV6 = "fdfe:dcba:9876::1/126"

// A privileged helper never reads arbitrary config, runs arbitrary commands,
// accepts a caller-supplied executable path or opens a TCP control listener.
const macTunInstallPath = "/Library/Application Support/Litchi Preview.app/Contents"
const macTunSocketPath = "/Library/Litchi Preview Runtime/tun.sock"
const macTunLockPath = "/Library/Litchi Preview Runtime/tun.lock"
const macTunMainPath = macTunInstallPath + "/Resources/litchi-core"
const macTunClientPath = macTunInstallPath + "/MacOS/litchi-desktop-preview"

type macTunRequest struct {
	Action        string `json:"action"`
	MainProxyPort int    `json:"main_proxy_port,omitempty"`
}
type macTunStatus struct {
	State     string `json:"state"`
	Interface string `json:"interface,omitempty"`
	Error     string `json:"error,omitempty"`
}

func macProcessPath(pid int) (string, error) {
	if pid <= 1 {
		return "", errors.New("invalid peer")
	}
	var buf [4096]byte
	n := C.litchi_process_path(C.int(pid), (*C.char)(unsafe.Pointer(&buf[0])), C.int(len(buf)))
	if n <= 0 || int(n) >= len(buf) {
		return "", errors.New("unavailable peer process path")
	}
	return strings.TrimRight(string(buf[:int(n)]), "\x00"), nil
}
func macTrustedPath(path string) bool {
	if !filepath.IsAbs(path) {
		return false
	}
	// Every ancestor must be a real root-owned path, never group/world
	// writable. This also guards against user-controlled symlink substitution.
	for p := path; ; p = filepath.Dir(p) {
		var stat unix.Stat_t
		if unix.Lstat(p, &stat) != nil || stat.Uid != 0 || stat.Mode&0022 != 0 || stat.Mode&unix.S_IFMT == unix.S_IFLNK {
			return false
		}
		if p == path && (stat.Mode&unix.S_IFMT != unix.S_IFREG || stat.Mode&0111 == 0) {
			return false
		}
		if p != path && stat.Mode&unix.S_IFMT != unix.S_IFDIR {
			return false
		}
		if p == "/" {
			return true
		}
	}
}
func macPeer(conn *net.UnixConn, expectedPath string) (int, error) {
	fd, err := conn.SyscallConn()
	if err != nil {
		return 0, err
	}
	pid := -1
	var uid uint32
	var peerErr error
	if err = fd.Control(func(raw uintptr) {
		pid = int(C.litchi_peer_pid(C.int(raw)))
		var creds *unix.Xucred
		creds, peerErr = unix.GetsockoptXucred(int(raw), unix.SOL_LOCAL, unix.LOCAL_PEERCRED)
		if peerErr == nil && creds != nil && creds.Ngroups > 0 {
			uid = creds.Uid
		} else {
			peerErr = errors.New("peer credentials unavailable")
		}
	}); err != nil {
		return 0, err
	}
	if peerErr != nil || uid == 0 || pid <= 1 {
		return 0, errors.New("invalid unprivileged peer")
	}
	path, err := macProcessPath(pid)
	if err != nil || path != expectedPath || !macTrustedPath(path) {
		return 0, errors.New("peer is not installed Litchi app")
	}
	return pid, nil
}
func macMainCoreOwnsPort(port int, parent int) bool {
	if port <= 0 || port > 65535 {
		return false
	}
	output, err := exec.Command("/usr/sbin/lsof", "-nP", "-a", "-iTCP@127.0.0.1:"+strconv.Itoa(port), "-sTCP:LISTEN", "-t").Output()
	if err != nil {
		return false
	}
	pids := strings.Fields(string(output))
	if len(pids) != 1 {
		return false
	}
	pid, err := strconv.Atoi(pids[0])
	if err != nil || pid <= 1 {
		return false
	}
	path, err := macProcessPath(pid)
	return err == nil && path == macTunMainPath && macTrustedPath(path) && int(C.litchi_process_parent(C.int(pid))) == parent
}
func macTunConfig(port int) (string, error) {
	if port <= 0 || port > 65535 {
		return "", errors.New("invalid main proxy port")
	}
	// macOS sing-tun assigns an available utun name. The caller must verify
	// that both address families and both public egress routes belong to it.
	config := map[string]any{
		"log": map[string]any{"level": "warn"},
		"inbounds": []any{map[string]any{
			"type": "tun", "tag": "tun-in", "address": []string{macTunBridgeAddress, macTunBridgeAddressV6},
			"mtu": 1400, "auto_route": true, "strict_route": true, "stack": "system",
		}},
		"outbounds": []any{
			map[string]any{"type": "socks", "tag": "main-core", "server": "127.0.0.1", "server_port": port, "version": "5"},
			map[string]any{"type": "direct", "tag": "direct"},
		},
		"route": map[string]any{
			"auto_detect_interface": true,
			"rules": []any{
				map[string]any{"process_path": []string{macTunMainPath}, "outbound": "direct"},
				map[string]any{"port": 53, "outbound": "main-core"},
				// Routing mode and LAN policy belong to the main core.
			},
			"final": "main-core",
		},
	}
	raw, err := json.Marshal(config)
	return string(raw), err
}

var errMacTunAbsent = errors.New("TUN interface not ready")

func macTunInterface(requireBoth bool) (string, error) {
	list, err := net.Interfaces()
	if err != nil {
		return "", err
	}
	found := ""
	for _, item := range list {
		if !strings.HasPrefix(item.Name, "utun") || item.Flags&net.FlagUp == 0 {
			continue
		}
		addresses, err := item.Addrs()
		if err != nil {
			return "", err
		}
		has4, has6 := false, false
		for _, address := range addresses {
			raw := address.String()
			// net.Interface.Addrs may include a zone (remove only for IP parsing).
			ip, _, err := net.ParseCIDR(raw)
			if err != nil {
				continue
			}
			if ip.Equal(net.ParseIP("172.19.0.1")) {
				has4 = true
			}
			if ip.Equal(net.ParseIP("fdfe:dcba:9876::1")) {
				has6 = true
			}
		}
		if (has4 && has6) || (!requireBoth && (has4 || has6)) {
			if found != "" {
				return "", errors.New("ambiguous TUN ownership")
			}
			found = item.Name
		}
	}
	if found == "" {
		return "", errMacTunAbsent
	}
	return found, nil
}
func macRouteInterface(address string) (string, error) {
	ip, err := netip.ParseAddr(address)
	if err != nil {
		return "", err
	}
	args := []string{"-n", "get"}
	if ip.Is6() {
		args = append(args, "-inet6")
	}
	args = append(args, address)
	cmd := exec.Command("/sbin/route", args...)
	raw, err := cmd.Output()
	if err != nil {
		return "", errors.New("route read failed")
	}
	for _, line := range strings.Split(string(raw), "\n") {
		if key, value, ok := strings.Cut(strings.TrimSpace(line), ":"); ok && key == "interface" {
			name := strings.TrimSpace(value)
			if name != "" {
				return name, nil
			}
		}
	}
	return "", errors.New("route interface unavailable")
}
func macRoutesReady(name string) bool {
	for _, ip := range []string{"203.0.113.44", "8.8.8.8", "2001:db8::44", "2606:4700:4700::1111"} {
		iface, err := macRouteInterface(ip)
		if err != nil || iface != name {
			return false
		}
	}
	return true
}
func macReadRequest(reader *bufio.Reader) (macTunRequest, error) {
	var request macTunRequest
	line, err := reader.ReadSlice('\n')
	if err != nil {
		return request, err
	}
	d := json.NewDecoder(strings.NewReader(string(line)))
	d.DisallowUnknownFields()
	if err = d.Decode(&request); err != nil {
		return request, err
	}
	if d.Decode(new(any)) != io.EOF {
		return request, errors.New("invalid request")
	}
	if request.Action != "start" && request.MainProxyPort != 0 {
		return request, errors.New("unexpected port")
	}
	switch request.Action {
	case "start", "status", "stop":
		return request, nil
	}
	return request, errors.New("invalid action")
}
func macSend(conn *net.UnixConn, state macTunStatus) error {
	if err := conn.SetWriteDeadline(time.Now().Add(2 * time.Second)); err != nil {
		return err
	}
	return json.NewEncoder(conn).Encode(state)
}

func macTunSession(conn *net.UnixConn, expectedClient string) (sessionErr error) {
	defer conn.Close()
	peer, err := macPeer(conn, expectedClient)
	if err != nil {
		return err
	}
	var bridge nativeCore
	active := false
	interfaceName := ""
	// Session is bound to this kernel-authenticated connection. EOF, stop,
	// timeout or process death closes the privileged core and its routes.
	defer func() {
		if active {
			if err := bridge.stop(); err != nil {
				sessionErr = fmt.Errorf("TUN teardown failed: %w", err)
			}
		}
	}()
	reader := bufio.NewReaderSize(conn, 1024)
	for {
		if err := conn.SetReadDeadline(time.Now().Add(4 * time.Second)); err != nil {
			return err
		}
		request, err := macReadRequest(reader)
		if err != nil {
			return err
		}
		switch request.Action {
		case "start":
			if active {
				return errors.New("TUN already active")
			}
			if !macMainCoreOwnsPort(request.MainProxyPort, peer) {
				return errors.New("main core listener does not belong to authenticated app")
			}
			config, err := macTunConfig(request.MainProxyPort)
			if err != nil {
				return err
			}
			// A matching interface pre-existing before our start is a conflict.
			if _, err := macTunInterface(false); err == nil {
				return errors.New("TUN already exists")
			}
			if err = bridge.start(config, ""); err != nil {
				return fmt.Errorf("TUN start failed: %w", err)
			}
			active = true
			deadline := time.Now().Add(6 * time.Second)
			for time.Now().Before(deadline) {
				interfaceName, err = macTunInterface(true)
				if err == nil && macRoutesReady(interfaceName) {
					break
				}
				time.Sleep(150 * time.Millisecond)
			}
			if interfaceName == "" || !macRoutesReady(interfaceName) {
				return errors.New("dual-stack route ownership not confirmed")
			}
			if err = macSend(conn, macTunStatus{State: "running", Interface: interfaceName}); err != nil {
				return err
			}
		case "status":
			if !active {
				if err = macSend(conn, macTunStatus{State: "idle"}); err != nil {
					return err
				}
				continue
			}
			observed, err := macTunInterface(true)
			if err != nil || observed != interfaceName || !macRoutesReady(interfaceName) {
				return errors.New("TUN route ownership lost")
			}
			if err = macSend(conn, macTunStatus{State: "running", Interface: interfaceName}); err != nil {
				return err
			}
		case "stop":
			if active {
				if err = bridge.stop(); err != nil {
					return err
				}
				active = false
				deadline := time.Now().Add(6 * time.Second)
				for time.Now().Before(deadline) {
					if _, err = net.InterfaceByName(interfaceName); err != nil {
						break
					}
					time.Sleep(150 * time.Millisecond)
				}
				if _, err = net.InterfaceByName(interfaceName); err == nil {
					return errors.New("TUN interface still exists")
				}
			}
			if err = macSend(conn, macTunStatus{State: "stopped"}); err != nil {
				return err
			}
			return nil
		}
	}
}

func macTunAcquireLock(path string) (int, error) {
	if !macTrustedDirectory(filepath.Dir(path)) {
		return -1, errors.New("unsafe TUN runtime directory")
	}
	fd, err := unix.Open(path, unix.O_RDWR|unix.O_CREAT|unix.O_NOFOLLOW|unix.O_CLOEXEC, 0600)
	if err != nil {
		return -1, err
	}
	var stat unix.Stat_t
	if err = unix.Fstat(fd, &stat); err != nil || stat.Uid != 0 || stat.Mode&unix.S_IFMT != unix.S_IFREG || stat.Mode&0777 != 0600 || stat.Nlink != 1 {
		unix.Close(fd)
		return -1, errors.New("unsafe TUN lock")
	}
	if err = unix.Flock(fd, unix.LOCK_EX|unix.LOCK_NB); err != nil {
		unix.Close(fd)
		return -1, fmt.Errorf("TUN helper already running: %w", err)
	}
	return fd, nil
}
func macTrustedDirectory(path string) bool {
	if !filepath.IsAbs(path) {
		return false
	}
	for p := path; ; p = filepath.Dir(p) {
		var st unix.Stat_t
		if unix.Lstat(p, &st) != nil || st.Uid != 0 || st.Mode&0022 != 0 || st.Mode&unix.S_IFMT != unix.S_IFDIR {
			return false
		}
		if p == "/" {
			return true
		}
	}
}
func macTunRecoverSocket(path string) error {
	if !macTrustedDirectory(filepath.Dir(path)) {
		return errors.New("unsafe TUN runtime directory")
	}
	var before unix.Stat_t
	if err := unix.Lstat(path, &before); err != nil {
		if errors.Is(err, unix.ENOENT) {
			return nil
		}
		return err
	}
	if before.Uid != 0 || before.Mode&unix.S_IFMT != unix.S_IFSOCK || before.Mode&0777 != 0666 {
		return errors.New("foreign TUN socket")
	}
	conn, err := net.DialTimeout("unix", path, time.Second)
	if err == nil {
		conn.Close()
		return errors.New("TUN socket is live")
	}
	if !errors.Is(err, unix.ECONNREFUSED) {
		return fmt.Errorf("TUN socket liveness not confirmed: %w", err)
	}
	var after unix.Stat_t
	if err = unix.Lstat(path, &after); err != nil || after.Dev != before.Dev || after.Ino != before.Ino || after.Uid != before.Uid || after.Mode != before.Mode {
		return errors.New("TUN socket changed during recovery")
	}
	if _, err = macTunInterface(false); !errors.Is(err, errMacTunAbsent) {
		return errors.New("previous TUN interface still present")
	}
	return unix.Unlink(path)
}

func runMacTunHelper() error {
	if os.Geteuid() != 0 || !macTrustedPath(macTunMainPath) || !macTrustedPath(macTunClientPath) {
		return errors.New("root-owned installed binaries required")
	}
	actual, err := os.Executable()
	if err != nil || actual != macTunMainPath {
		return errors.New("helper must execute from its fixed root-owned installation")
	}
	// Serialize helper instances. Recover only a verified dead root-owned socket.
	if !macTrustedDirectory("/Library") {
		return errors.New("unsafe TUN runtime parent")
	}
	if err := os.Mkdir(filepath.Dir(macTunSocketPath), 0755); err != nil && !errors.Is(err, os.ErrExist) {
		return err
	}
	// Only this product-owned directory is created. No parent permissions change.
	if !macTrustedDirectory(filepath.Dir(macTunSocketPath)) {
		return errors.New("unsafe TUN runtime directory")
	}
	lock, err := macTunAcquireLock(macTunLockPath)
	if err != nil {
		return err
	}
	defer unix.Close(lock)
	if err = macTunRecoverSocket(macTunSocketPath); err != nil {
		return err
	}
	address := &net.UnixAddr{Name: macTunSocketPath, Net: "unix"}
	listener, err := net.ListenUnix("unix", address)
	if err != nil {
		return err
	}
	defer listener.Close()
	listener.SetUnlinkOnClose(true)
	if err = os.Chmod(macTunSocketPath, 0666); err != nil {
		return err
	}
	signals := make(chan os.Signal, 1)
	signal.Notify(signals, os.Interrupt, syscall.SIGTERM)
	defer signal.Stop(signals)
	var active *net.UnixConn
	var mu sync.Mutex
	done := make(chan struct{})
	defer close(done)
	go func() {
		select {
		case <-signals:
			_ = listener.Close()
			mu.Lock()
			if active != nil {
				_ = active.Close()
			}
			mu.Unlock()
		case <-done:
		}
	}()
	for {
		conn, err := listener.AcceptUnix()
		if err != nil {
			return err
		}
		mu.Lock()
		active = conn
		mu.Unlock()
		// One active session at a time, bounded read deadlines and kernel
		// identity before any input. There is no second configuration path.
		err = macTunSession(conn, macTunClientPath)
		mu.Lock()
		active = nil
		mu.Unlock()
		if err != nil {
			fmt.Fprintln(os.Stderr, "macOS TUN session ended:", err)
			if _, remaining := macTunInterface(false); remaining == nil {
				return errors.New("TUN teardown not confirmed; refusing another session")
			}
		}
	}
}

// CLI integration remains internal and refuses arbitrary args, paths or shell.
func runTunServiceCommand(args []string) (bool, int) {
	if len(args) == 0 || args[0] != "tun-service" {
		return false, 0
	}
	if len(args) != 2 || args[1] != "run" {
		fmt.Fprintln(os.Stderr, "macOS TUN helper accepts only tun-service run")
		return true, 2
	}
	if err := runMacTunHelper(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		return true, 1
	}
	return true, 0
}
