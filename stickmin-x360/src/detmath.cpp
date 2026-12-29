// Test builds only: one trig implementation for both architectures, so a hash mismatch can only come from the port.
// glibc's own sinf/cosf/atan2f are not guaranteed to round alike on x86-64 and PowerPC.
#include <cmath>

namespace {
constexpr double kPi = 3.14159265358979323846;

double sine(double x) {
    x -= 2 * kPi * double((long long)(x / (2 * kPi) + (x < 0 ? -0.5 : 0.5)));
    if (x > kPi / 2) x = kPi - x;
    if (x < -kPi / 2) x = -kPi - x;
    double x2 = x * x, t = x, s = x;
    for (int k = 1; k < 11; ++k) {
        t *= -x2 / ((2 * k) * (2 * k + 1));
        s += t;
    }
    return s;
}

double arctan(double x) {  // |x| <= 1
    for (int i = 0; i < 3; ++i) x = x / (1 + std::sqrt(1 + x * x));
    double x2 = x * x, t = x, s = x;
    for (int k = 1; k < 14; ++k) {
        t *= -x2;
        s += t / (2 * k + 1);
    }
    return s * 8;
}
}  // namespace

extern "C" float __wrap_sinf(float x) { return float(sine(x)); }
extern "C" float __wrap_cosf(float x) { return float(sine(double(x) + kPi / 2)); }
extern "C" float __wrap_atan2f(float y, float x) {
    if (x == 0 && y == 0) return 0;
    double ay = std::fabs(double(y)), ax = std::fabs(double(x));
    double a = ay <= ax ? arctan(ay / ax) : kPi / 2 - arctan(ax / ay);
    if (x < 0) a = kPi - a;
    return float(y < 0 ? -a : a);
}
// GCC fuses sinf + cosf of the same argument into this one.
extern "C" void __wrap_sincosf(float x, float* s, float* c) {
    *s = __wrap_sinf(x);
    *c = __wrap_cosf(x);
}
