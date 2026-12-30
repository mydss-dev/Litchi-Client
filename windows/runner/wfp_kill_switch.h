#ifndef RUNNER_WFP_KILL_SWITCH_H_
#define RUNNER_WFP_KILL_SWITCH_H_

#include <windows.h>

#include <string>
#include <vector>

// Owns a dynamic Windows Filtering Platform session. Every filter is removed
// automatically when the session is closed or the runner process exits.
class WfpKillSwitch {
 public:
  WfpKillSwitch() = default;
  ~WfpKillSwitch();

  WfpKillSwitch(const WfpKillSwitch&) = delete;
  WfpKillSwitch& operator=(const WfpKillSwitch&) = delete;

  bool Engage(const std::wstring& core_path,
              const std::wstring& interface_alias,
              std::string* error);
  void Disengage();
  bool TryDisengage();
  bool IsEngaged() const { return engine_ != nullptr; }
  bool IsHealthy() const;

 private:
  HANDLE engine_ = nullptr;
  std::vector<UINT64> filters_;
};

#endif  // RUNNER_WFP_KILL_SWITCH_H_
