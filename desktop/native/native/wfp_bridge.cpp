#include "wfp_kill_switch.h"
#include <new>
#include <cstring>

extern "C" {
void* litchi_wfp_create() { return new(std::nothrow) WfpKillSwitch(); }
int litchi_wfp_engage(void* handle, const wchar_t* path, const wchar_t* alias,
                     char* error, size_t capacity) {
  if (!handle || !path || !alias || !error || capacity == 0) return 0;
  try {
    std::string message;
    auto* guard = static_cast<WfpKillSwitch*>(handle);
    if (guard->Engage(path, alias, &message)) return 1;
    const size_t count = (message.size() < capacity-1) ? message.size() : capacity-1;
    std::memcpy(error, message.data(), count);
    error[count] = '\0';
    return 0;
  } catch (...) { return 0; }
}
int litchi_wfp_healthy(void* handle) {
  return handle && static_cast<WfpKillSwitch*>(handle)->IsHealthy();
}
int litchi_wfp_disengage(void* handle) {
  return handle && static_cast<WfpKillSwitch*>(handle)->TryDisengage();
}
void litchi_wfp_destroy(void* handle) { delete static_cast<WfpKillSwitch*>(handle); }
}
