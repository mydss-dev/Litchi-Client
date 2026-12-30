//go:build windows

package main

import (
	"bufio"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"time"
	"unsafe"

	"golang.org/x/sys/windows"
)

// Only the service launches the fixed installed helper; the authenticated
// control request never supplies an executable, path, or command line.
type serviceWFP struct {
	cmd        *exec.Cmd
	input      io.WriteCloser
	output     *bufio.Reader
	outputFile *os.File
	done       chan error
	owner      windows.Handle
	ownerPID   uint32
	pending    chan error
}

func openProtectionOwner(port int, ownerPID uint32, corePath string) (windows.Handle, error) {
	if ownerPID == 0 {
		return 0, fmt.Errorf("missing protection owner")
	}
	if err := verifyPortListenerIsSelf(port, corePath); err != nil {
		return 0, err
	}
	corePID, err := getTcpListenerPID(uint16(port))
	if err != nil {
		return 0, err
	}
	snapshot, err := windows.CreateToolhelp32Snapshot(windows.TH32CS_SNAPPROCESS, 0)
	if err != nil {
		return 0, err
	}
	defer windows.CloseHandle(snapshot)
	entry := windows.ProcessEntry32{Size: uint32(unsafe.Sizeof(windows.ProcessEntry32{}))}
	found := false
	for err = windows.Process32First(snapshot, &entry); err == nil; err = windows.Process32Next(snapshot, &entry) {
		if entry.ProcessID == corePID {
			found = entry.ParentProcessID == ownerPID
			break
		}
	}
	if !found {
		return 0, fmt.Errorf("protection owner is not the main core parent")
	}
	owner, err := windows.OpenProcess(windows.SYNCHRONIZE|windows.PROCESS_QUERY_LIMITED_INFORMATION, false, ownerPID)
	if err != nil {
		return 0, err
	}
	core, err := windows.OpenProcess(windows.PROCESS_QUERY_LIMITED_INFORMATION, false, corePID)
	if err != nil {
		windows.CloseHandle(owner)
		return 0, err
	}
	var ownerCreated, coreCreated, exit, kernel, user windows.Filetime
	ownerErr := windows.GetProcessTimes(owner, &ownerCreated, &exit, &kernel, &user)
	coreErr := windows.GetProcessTimes(core, &coreCreated, &exit, &kernel, &user)
	windows.CloseHandle(core)
	if ownerErr != nil || coreErr != nil || ownerCreated.Nanoseconds() > coreCreated.Nanoseconds() {
		windows.CloseHandle(owner)
		return 0, fmt.Errorf("protection owner identity changed")
	}
	state, err := windows.WaitForSingleObject(owner, 0)
	if err != nil || state != uint32(windows.WAIT_TIMEOUT) {
		windows.CloseHandle(owner)
		return 0, fmt.Errorf("protection owner no longer running")
	}
	return owner, nil
}

func launchServiceWFP(corePath string, owner windows.Handle, ownerPID uint32) (*serviceWFP, error) {
	if err := verifyInstallPathSafety(corePath); err != nil {
		return nil, err
	}
	actualCore, err := filepath.EvalSymlinks(corePath)
	if err != nil || !strings.EqualFold(filepath.Clean(actualCore), filepath.Clean(corePath)) {
		return nil, fmt.Errorf("installed core path redirected")
	}
	helper := filepath.Join(filepath.Dir(corePath), "litchi-desktop-preview.exe")
	resolved, err := filepath.EvalSymlinks(helper)
	if err != nil || !strings.EqualFold(filepath.Clean(resolved), filepath.Clean(helper)) {
		return nil, fmt.Errorf("installed WFP helper path unavailable or redirected")
	}
	if err := verifyInstallPathSafety(resolved); err != nil {
		return nil, err
	}
	cmd := exec.Command(helper, "--wfp-service-helper")
	cmd.Dir = filepath.Dir(helper)
	cmd.SysProcAttr = &syscall.SysProcAttr{HideWindow: true}
	childIn, input, err := os.Pipe()
	if err != nil {
		return nil, err
	}
	output, childOut, err := os.Pipe()
	if err != nil {
		childIn.Close()
		input.Close()
		return nil, err
	}
	cmd.Stdin = childIn
	cmd.Stdout = childOut
	err = cmd.Start()
	childIn.Close()
	childOut.Close()
	if err != nil {
		input.Close()
		output.Close()
		return nil, err
	}
	h := &serviceWFP{cmd: cmd, input: input, output: bufio.NewReader(output), outputFile: output, done: make(chan error, 1), owner: owner, ownerPID: ownerPID}
	go func() { h.done <- cmd.Wait(); close(h.done) }()
	return h, nil
}

func (h *serviceWFP) request(verb string) error {
	if h.pending != nil {
		select {
		case <-h.pending:
			h.pending = nil
		default:
			return fmt.Errorf("previous WFP request still unresolved")
		}
	}
	select {
	case <-h.done:
		return fmt.Errorf("WFP helper exited")
	default:
	}
	result := make(chan error, 1)
	h.pending = result
	go func() {
		if _, err := io.WriteString(h.input, verb+"\n"); err != nil {
			result <- err
			return
		}
		line, err := h.output.ReadString('\n')
		if err != nil {
			result <- err
			return
		}
		line = strings.TrimSpace(line)
		if line != "OK" {
			result <- fmt.Errorf("WFP helper: %s", line)
			return
		}
		result <- nil
	}()
	select {
	case err := <-result:
		h.pending = nil
		return err
	case <-time.After(3 * time.Second):
		// Never tear down the guard merely because health is unconfirmed.
		return fmt.Errorf("WFP helper request timed out")
	}
}

func (h *serviceWFP) ownerAlive() bool {
	state, err := windows.WaitForSingleObject(h.owner, 0)
	return err == nil && state == uint32(windows.WAIT_TIMEOUT)
}

// Release must be acknowledged, or the helper's exact process must exit so
// its dynamic WFP session cannot outlive it. Never terminate a PID by number.
func (h *serviceWFP) close() error {
	err := h.request("release")
	_ = h.input.Close()
	select {
	case <-h.done:
	case <-time.After(3 * time.Second):
		_ = h.cmd.Process.Kill()
		select {
		case <-h.done:
		case <-time.After(3 * time.Second):
			return fmt.Errorf("WFP helper exit unconfirmed")
		}
	}
	h.outputFile.Close()
	windows.CloseHandle(h.owner)
	// Even an unacknowledged release is confirmed by dynamic session exit.
	_ = err
	return nil
}

func (r *tunRuntime) releaseProtectionLocked() error {
	if r.wfp == nil {
		return nil
	}
	if err := r.wfp.close(); err != nil {
		return err
	}
	r.wfp = nil
	return nil
}

func (r *tunRuntime) protection(enabled bool, ownerPID uint32) error {
	r.mu.Lock()
	defer r.mu.Unlock()
	if r.wfp != nil && r.wfp.ownerPID != ownerPID {
		return fmt.Errorf("protection belongs to another session")
	}
	if !enabled {
		return r.releaseProtectionLocked()
	}
	if r.state != "running" {
		return fmt.Errorf("TUN is not running")
	}
	if r.wfp != nil {
		if !r.wfp.ownerAlive() {
			return fmt.Errorf("previous protection owner exited")
		}
		return r.wfp.request("health")
	}
	owner, err := openProtectionOwner(r.mainProxyPort, ownerPID, r.mainCoreExePath)
	if err != nil {
		return err
	}
	h, err := launchServiceWFP(r.mainCoreExePath, owner, ownerPID)
	if err != nil {
		windows.CloseHandle(owner)
		return err
	}
	// Retain ownership before engaging, including an uncertain error.
	r.wfp = h
	go r.monitorProtectionOwner(h)
	if err := h.request("engage"); err != nil {
		return err
	}
	return h.request("health")
}

func (r *tunRuntime) monitorProtectionOwner(h *serviceWFP) {
	ticker := time.NewTicker(time.Second)
	defer ticker.Stop()
	for range ticker.C {
		r.mu.Lock()
		if r.wfp != h {
			r.mu.Unlock()
			return
		}
		if h.ownerAlive() {
			r.mu.Unlock()
			continue
		}
		// The GUI crashed: stop its TUN before releasing dynamic filters.
		if r.stopLocked("protection owner exited") == nil {
			_ = r.releaseProtectionLocked()
		}
		r.mu.Unlock()
	}
}
