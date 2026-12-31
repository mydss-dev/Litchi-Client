#import <Foundation/Foundation.h>
#import <SystemConfiguration/SystemConfiguration.h>
#import <Security/Security.h>
#include <stdlib.h>
#include <stdbool.h>
#include <unistd.h>
#include <string.h>

// Only touch the six HTTP(S) proxy fields we own. The service ID (not name)
// identifies each service even after it is renamed. Preserve the whole
// remaining configuration, including bypass lists, DNS, and unrelated proxies.
static NSArray<NSArray<NSString *> *> *groups(void) {
    return @[@[@"HTTPEnable", @"HTTPProxy", @"HTTPPort"],
             @[@"HTTPSEnable", @"HTTPSProxy", @"HTTPSPort"]];
}
static NSDictionary *subset(NSDictionary *source, NSArray *keys) {
    NSMutableDictionary *out = [NSMutableDictionary dictionary];
    for (NSString *key in keys) if (source[key]) out[key] = source[key];
    return out;
}
static NSDictionary *replacement(NSArray *keys, unsigned short port) {
    return @{keys[0]:@1, keys[1]:@"127.0.0.1", keys[2]:@(port)};
}
static BOOL matches(NSDictionary *current, NSArray *keys, unsigned short port) {
    return [subset(current, keys) isEqualToDictionary:replacement(keys, port)];
}
static void replace(NSMutableDictionary *config, NSArray *keys, NSDictionary *values) {
    for (NSString *key in keys) [config removeObjectForKey:key];
    [config addEntriesFromDictionary:values];
}
static BOOL conflict(NSDictionary *config) {
    for (NSString *key in @[@"ProxyAutoConfigEnable", @"ProxyAutoDiscoveryEnable", @"SOCKSEnable"]) {
        if ([config[key] respondsToSelector:@selector(boolValue)] && [config[key] boolValue]) return YES;
    }
    return NO;
}
static NSString *failure(NSString *reason) {
    return reason;
}
static BOOL persist(NSString *path, NSDictionary *snapshot) {
    NSData *data = [NSPropertyListSerialization dataWithPropertyList:snapshot format:NSPropertyListBinaryFormat_v1_0 options:0 error:NULL];
    return data && [data writeToFile:path options:NSDataWritingAtomic error:NULL];
}
static id load(NSString *path, NSString **error) {
    if (![[NSFileManager defaultManager] fileExistsAtPath:path]) return nil;
    NSData *data = [NSData dataWithContentsOfFile:path];
    NSDictionary *obj = data && data.length <= 1024*1024 ? [NSPropertyListSerialization propertyListWithData:data options:NSPropertyListImmutable format:NULL error:NULL] : nil;
    if (![obj isKindOfClass:[NSDictionary class]] || ![obj[@"services"] isKindOfClass:[NSDictionary class]]
        || ![obj[@"owner"] isKindOfClass:[NSNumber class]] || [obj[@"owner"] intValue] <= 0 || [obj[@"owner"] intValue] > 65535
        || (obj[@"pending"] && (![obj[@"pending"] isKindOfClass:[NSNumber class]] || [obj[@"pending"] intValue] <= 0 || [obj[@"pending"] intValue] > 65535))) {
        *error = failure(@"代理恢复记录无效，请检查系统代理");
        return nil;
    }
    for (id idValue in obj[@"services"]) {
        NSArray *value = obj[@"services"][idValue];
        if (![idValue isKindOfClass:[NSString class]] || ![value isKindOfClass:[NSArray class]] || [value count] != 2) {
            *error = failure(@"代理恢复记录无效，请检查系统代理"); return nil;
        }
        for (NSUInteger i=0;i<2;i++) {
            if (![value[i] isKindOfClass:[NSDictionary class]] || ![value[i] isEqualToDictionary:subset(value[i],groups()[i])]) {
                *error = failure(@"代理恢复记录包含非代理配置"); return nil;
            }
        }
    }
    return obj;
}

static NSDictionary *enabledServices(SCPreferencesRef prefs) {
    SCNetworkSetRef set = SCNetworkSetCopyCurrent(prefs);
    if (!set) return nil;
    NSArray *services = CFBridgingRelease(SCNetworkSetCopyServices(set));
    CFRelease(set);
    if (!services) return nil;
    NSMutableDictionary *out = [NSMutableDictionary dictionary];
    for (id obj in services) {
        SCNetworkServiceRef service = (__bridge SCNetworkServiceRef)obj;
        if (!SCNetworkServiceGetEnabled(service)) continue;
        NSString *key = (__bridge NSString *)SCNetworkServiceGetServiceID(service);
        if (!key) return nil;
        SCNetworkProtocolRef protocol = SCNetworkServiceCopyProtocol(service, kSCNetworkProtocolTypeProxies);
        if (!protocol) return nil; // Do not pretend an unconfigured enabled path is proxied.
        out[key] = CFBridgingRelease(protocol);
    }
    return out;
}
static NSDictionary *configuration(id protocol) {
    SCNetworkProtocolRef p = (__bridge SCNetworkProtocolRef)protocol;
    if (!SCNetworkProtocolGetEnabled(p)) return nil;
    NSDictionary *config = (__bridge NSDictionary *)SCNetworkProtocolGetConfiguration(p);
    return config ?: @{};
}
static BOOL stage(id protocol, NSDictionary *config) {
    return SCNetworkProtocolSetConfiguration((__bridge SCNetworkProtocolRef)protocol, (__bridge CFDictionaryRef)config);
}

// Operation codes: 0 = read ownership, 1 = enable, 2 = recover, 3 = hold.
// Result: -1 = error, 0 = confirmed not owned, 1 = success/confirmed owned.
// SCPreferences lock covers read, staging and commit as a single transaction.
static int transact(NSString *path, int operation, unsigned short from, unsigned short to, NSString **error) {
    // Ownership health observes current OS fields, independently of whether a
    // recovery marker is readable. A corrupted marker must prevent restore or
    // repointing, but must not misreport an unchanged active blocked listener.
    NSDictionary *snapshot = operation == 0 ? nil : load(path,error);
    if (*error) return -1;
    if (operation == 2 && !snapshot) return 1;
    if ((operation == 1 && snapshot) || (operation == 3 && (!snapshot || [snapshot[@"owner"] unsignedShortValue] != from || snapshot[@"pending"]))) {
        *error = failure(@"代理归属无法确认，请先恢复旧设置"); return -1;
    }

    AuthorizationRef auth = NULL;
    SCPreferencesRef prefs = NULL;
    if (operation == 0) {
        prefs = SCPreferencesCreate(NULL, CFSTR("Litchi Preview"), NULL);
    } else {
        // No automatic privilege escalation or command injection. macOS owns
        // any interactive authorization required for network preference writes.
        if (geteuid() == 0) {
            // Only used by the isolated elevated acceptance; normal GUI runs unprivileged.
            prefs = SCPreferencesCreate(NULL, CFSTR("Litchi Preview"), NULL);
        } else {
            AuthorizationItem right = {"system.services.systemconfiguration.network",0,NULL,0};
            AuthorizationRights rights = {1,&right};
            OSStatus status = AuthorizationCreate(&rights, kAuthorizationEmptyEnvironment,
                kAuthorizationFlagInteractionAllowed | kAuthorizationFlagExtendRights | kAuthorizationFlagPreAuthorize,
                &auth);
            if (status == errAuthorizationSuccess)
                prefs = SCPreferencesCreateWithAuthorization(NULL, CFSTR("Litchi Preview"), NULL, auth);
        }
    }
    if (!prefs) {
        if (auth) AuthorizationFree(auth, kAuthorizationFlagDefaults);
        *error = failure(@"无法访问 macOS 网络设置或未授权"); return -1;
    }
    BOOL locked = NO;
    int result = -1;
    @try {
        if (operation != 0) {
            locked = SCPreferencesLock(prefs, false);
            if (!locked) { *error = failure(@"网络配置正忙或授权已取消"); return -1; }
        }
        if (operation != 2) {
            NSDictionary *services = enabledServices(prefs);
            if (!services || services.count == 0) {
                *error = failure(@"没有可确认的 macOS 网络服务"); return -1;
            }
            if (operation == 0 || operation == 3) {
                if (operation == 3 && ![[NSSet setWithArray:services.allKeys] isEqualToSet:[NSSet setWithArray:[snapshot[@"services"] allKeys]]]) return 0;
                for (id protocol in services.allValues) {
                    NSDictionary *current = configuration(protocol);
                    if (!current || conflict(current)) return 0;
                    for (NSArray *keys in groups()) if (!matches(current, keys, from)) return 0;
                }
                if (operation == 0) return 1;
                NSMutableDictionary *pending = [snapshot mutableCopy];
                pending[@"pending"] = @(to);
                if (!persist(path,pending)) { *error = failure(@"无法写入代理恢复记录"); return -1; }
                snapshot = pending;
            } else {
                NSMutableDictionary *originals = [NSMutableDictionary dictionary];
                for (NSString *key in services) {
                    NSDictionary *current = configuration(services[key]);
                    if (!current || conflict(current)) {
                        *error = failure(@"网络服务未启用代理配置，或已有 PAC/SOCKS 代理；未修改"); return -1;
                    }
                    originals[key] = @[subset(current, groups()[0]), subset(current, groups()[1])];
                }
                snapshot = @{@"owner":@(to), @"services":originals};
                if (!persist(path,snapshot)) { *error = failure(@"无法写入代理恢复记录"); return -1; }
            }
            for (id protocol in services.allValues) {
                NSMutableDictionary *current = [configuration(protocol) mutableCopy];
                if (!current) { *error = failure(@"网络服务配置读取失败"); return -1; }
                for (NSArray *keys in groups()) replace(current,keys,replacement(keys,to));
                if (!stage(protocol,current)) { *error = failure(@"代理配置暂存失败"); return -1; }
            }
        } else {
            // Restore even if the location/active network changed. Never overwrite
            // a newer choice by another app, even if only one scheme changed.
            NSArray *all = CFBridgingRelease(SCNetworkServiceCopyAll(prefs));
            if (!all) { *error = failure(@"无法读取网络服务以恢复代理"); return -1; }
            NSMutableDictionary *services = [NSMutableDictionary dictionary];
            for (id obj in all) {
                SCNetworkServiceRef service = (__bridge SCNetworkServiceRef)obj;
                NSString *key = (__bridge NSString *)SCNetworkServiceGetServiceID(service);
                if (key) services[key] = obj;
            }
            for (NSString *key in snapshot[@"services"]) {
                id service = services[key];
                if (!service) continue; // service no longer exists
                SCNetworkProtocolRef p = SCNetworkServiceCopyProtocol((__bridge SCNetworkServiceRef)service,kSCNetworkProtocolTypeProxies);
                if (!p) continue; // its proxy protocol has been removed
                id protocol = CFBridgingRelease(p);
                NSDictionary *raw = (__bridge NSDictionary *)SCNetworkProtocolGetConfiguration((__bridge SCNetworkProtocolRef)protocol);
                NSMutableDictionary *current = [raw mutableCopy] ?: [NSMutableDictionary dictionary];
                BOOL changed = NO;
                NSArray *previous = snapshot[@"services"][key];
                for (NSUInteger i=0;i<2;i++) {
                    NSArray *keys=groups()[i];
                    if (matches(current,keys,[snapshot[@"owner"] unsignedShortValue]) ||
                        (snapshot[@"pending"] && matches(current,keys,[snapshot[@"pending"] unsignedShortValue]))) {
                        replace(current,keys,previous[i]); changed=YES;
                    }
                }
                if (changed && !stage(protocol,current)) { *error = failure(@"代理恢复暂存失败"); return -1; }
            }
        }
        if (!SCPreferencesCommitChanges(prefs) || !SCPreferencesApplyChanges(prefs)) {
            *error = failure(@"macOS 未确认提交或应用代理配置；恢复记录已保留"); return -1;
        }
        result = 1;
        if (operation == 2) {
            // Only after native commit and application both succeed.
            if (![[NSFileManager defaultManager] removeItemAtPath:path error:NULL]) {
                *error = failure(@"代理已恢复，但恢复记录未能清理"); return -1;
            }
        } else if (operation == 3) {
            NSDictionary *next = @{@"owner":@(to),@"services":snapshot[@"services"]};
            if (!persist(path,next)) { *error = failure(@"代理已切换，但恢复记录未确认"); return -1; }
        }
        return result;
    } @finally {
        if (locked) SCPreferencesUnlock(prefs);
        CFRelease(prefs);
        if (auth) AuthorizationFree(auth,kAuthorizationFlagDefaults);
    }
}
int litchi_macos_proxy(const char *path, int operation, unsigned short from, unsigned short to, char **message) {
    @autoreleasepool {
        NSString *file = [[NSString alloc] initWithUTF8String:path];
        NSString *error = nil;
        int result = file ? transact(file,operation,from,to,&error) : -1;
        if (result < 0) *message=strdup((error ?: @"macOS 代理操作失败").UTF8String);
        return result;
    }
}
void litchi_macos_proxy_free(char *message) { free(message); }
