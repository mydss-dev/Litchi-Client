//go:build !windows && !darwin

package main

func parentProcessAlive(pid int) bool {
	return pid > 0
}
