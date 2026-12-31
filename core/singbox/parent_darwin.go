//go:build darwin

package main

import "os"

// The child was launched directly by the Rust app. A different PPID indicates
// reparenting after app death; unlike kill(pid,0), this cannot confuse recycled PIDs.
func parentProcessAlive(pid int) bool {
    return pid > 1 && os.Getppid() == pid
}
