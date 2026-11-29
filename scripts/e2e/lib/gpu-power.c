// GPU energy and clock of an Apple silicon Mac, for `HostSampler` (power.mjs; docs/performance.md "Held frames").
// IOReport (no root): the "Energy Model" group's GPU energy and the "GPU Stats" P-state residency, once per interval.
// The GPU's busy share (ioreg's Device Utilization) stays near 70 % at any load, as the clock governor lowers the clock
// until it does: the watts and the clock say what the work costs.
//
// Build: cc -O2 gpu-power.c -o gpu-power -framework CoreFoundation -lIOReport (power.mjs does it on first use).
// Run: gpu-power <interval ms> [MHz of P-state 1] [MHz of P-state 2] ... (pmgr's voltage-states9-sram, from ioreg).
// Prints one line a sample: unix ms, GPU watts, mean MHz while active (0 when no table is given), active % of time.
#include <CoreFoundation/CoreFoundation.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/time.h>
#include <unistd.h>

typedef struct IOReportSubscriptionRef *IOReportSubscriptionRef;
extern CFDictionaryRef IOReportCopyChannelsInGroup(CFStringRef, CFStringRef, uint64_t, uint64_t, uint64_t);
extern void IOReportMergeChannels(CFDictionaryRef, CFDictionaryRef, CFTypeRef);
extern IOReportSubscriptionRef IOReportCreateSubscription(void *, CFMutableDictionaryRef, CFMutableDictionaryRef *,
                                                          uint64_t, CFTypeRef);
extern CFDictionaryRef IOReportCreateSamples(IOReportSubscriptionRef, CFMutableDictionaryRef, CFTypeRef);
extern CFDictionaryRef IOReportCreateSamplesDelta(CFDictionaryRef, CFDictionaryRef, CFTypeRef);
extern CFStringRef IOReportChannelGetGroup(CFDictionaryRef);
extern CFStringRef IOReportChannelGetChannelName(CFDictionaryRef);
extern CFStringRef IOReportChannelGetUnitLabel(CFDictionaryRef);
extern int64_t IOReportSimpleGetIntegerValue(CFDictionaryRef, int32_t *);
extern int32_t IOReportStateGetCount(CFDictionaryRef);
extern CFStringRef IOReportStateGetNameForIndex(CFDictionaryRef, int32_t);
extern int64_t IOReportStateGetResidency(CFDictionaryRef, int32_t);

#define MAX_STATES 32

static void cstr(CFStringRef a, char *buf, int n) {
  buf[0] = 0;
  if (a) CFStringGetCString(a, buf, n, kCFStringEncodingUTF8);
}

static double now_ms(void) {
  struct timeval tv;
  gettimeofday(&tv, NULL);
  return tv.tv_sec * 1000.0 + tv.tv_usec / 1000.0;
}

int main(int argc, char **argv) {
  int interval = argc > 1 ? atoi(argv[1]) : 1000;
  if (interval < 100) interval = 100;
  // MHz[s] for P-state s (state 0 is off); a P-state past the table counts as the last one.
  double mhz[MAX_STATES] = {0};
  int states = 0;
  for (int i = 2; i < argc && states < MAX_STATES - 1; i++) mhz[++states] = atof(argv[i]);

  CFDictionaryRef energy = IOReportCopyChannelsInGroup(CFSTR("Energy Model"), NULL, 0, 0, 0);
  CFDictionaryRef gpu = IOReportCopyChannelsInGroup(CFSTR("GPU Stats"), CFSTR("GPU Performance States"), 0, 0, 0);
  if (!energy || !gpu) {
    fprintf(stderr, "no IOReport channels\n");
    return 1;
  }
  CFMutableDictionaryRef chans = CFDictionaryCreateMutableCopy(NULL, 0, energy);
  IOReportMergeChannels(chans, gpu, NULL);
  CFMutableDictionaryRef sub_ch = NULL;
  IOReportSubscriptionRef sub = IOReportCreateSubscription(NULL, chans, &sub_ch, 0, NULL);
  if (!sub) {
    fprintf(stderr, "no IOReport subscription\n");
    return 1;
  }
  CFDictionaryRef prev = IOReportCreateSamples(sub, sub_ch, NULL);
  double t0 = now_ms();
  setvbuf(stdout, NULL, _IOLBF, 0);
  for (;;) {
    usleep(interval * 1000);
    CFDictionaryRef cur = IOReportCreateSamples(sub, sub_ch, NULL);
    double t1 = now_ms();
    CFDictionaryRef delta = IOReportCreateSamplesDelta(prev, cur, NULL);
    CFRelease(prev);
    prev = cur;
    CFArrayRef arr = CFDictionaryGetValue(delta, CFSTR("IOReportChannels"));
    double joules = 0, fsum = 0, all = 0, active = 0;
    for (CFIndex i = 0; arr && i < CFArrayGetCount(arr); i++) {
      CFDictionaryRef ch = CFArrayGetValueAtIndex(arr, i);
      char group[64], name[128];
      cstr(IOReportChannelGetGroup(ch), group, sizeof group);
      cstr(IOReportChannelGetChannelName(ch), name, sizeof name);
      if (strcmp(group, "Energy Model") == 0 && strcmp(name, "GPU Energy") == 0) {
        char unit[32];
        cstr(IOReportChannelGetUnitLabel(ch), unit, sizeof unit);
        double v = (double)IOReportSimpleGetIntegerValue(ch, NULL);
        if (strcmp(unit, "mJ") == 0) v /= 1e3;
        else if (strcmp(unit, "uJ") == 0) v /= 1e6;
        else if (strcmp(unit, "nJ") == 0) v /= 1e9;
        joules += v;
      } else if (strcmp(group, "GPU Stats") == 0 && strcmp(name, "GPUPH") == 0) {
        int n = IOReportStateGetCount(ch);
        for (int s = 0; s < n; s++) {
          char st[64];
          cstr(IOReportStateGetNameForIndex(ch, s), st, sizeof st);
          double r = (double)IOReportStateGetResidency(ch, s);
          all += r;
          if (strcmp(st, "OFF") == 0 || strcmp(st, "IDLE") == 0 || strcmp(st, "DOWN") == 0) continue;
          active += r;
          if (states) fsum += r * mhz[s < states ? s : states];
        }
      }
    }
    CFRelease(delta);
    double dt = (t1 - t0) / 1000.0;
    t0 = t1;
    printf("%.0f %.3f %.1f %.1f\n", t1, joules / dt, active > 0 && states ? fsum / active : 0, all > 0 ? 100.0 * active / all : 0);
  }
}
