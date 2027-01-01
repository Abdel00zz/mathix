# Zéros de zêta et escalier des nombres premiers, sans bibliothèque. Chaque nombre de la leçon sort d'ici.
import cmath, math, json
B = [1/6, -1/30, 1/42, -1/30, 5/66, -691/2730, 7/6, -3617/510]
def zeta(s, N=None):
    """Euler et Maclaurin : juste à 1e-10 près sur le domaine de la leçon."""
    N = N or max(20, int(abs(s.imag) / 2) + 20); r = sum(cmath.exp(-s * math.log(n)) for n in range(1, N)); L = math.log(N)
    r += cmath.exp((1 - s) * L) / (s - 1) + cmath.exp(-s * L) / 2; t = s * cmath.exp(-(s + 1) * L); f = 2
    for k, b in enumerate(B, 1):
        r += b * t / f; t *= (s + 2*k - 1) * (s + 2*k) / N**2; f *= (2*k + 1) * (2*k + 2)
    return r
def lgamma(z):
    r = 0
    while z.real < 12: r -= cmath.log(z); z += 1
    return r + (z - .5) * cmath.log(z) - z + .5 * math.log(2 * math.pi) + 1/(12*z) - 1/(360*z**3) + 1/(1260*z**5)
def theta(t): return lgamma(complex(.25, t/2)).imag - t/2 * math.log(math.pi)
def Z(t): return (cmath.exp(1j * theta(t)) * zeta(complex(.5, t))).real
def zeros(n):
    R = []; t, a = 10., Z(10.)
    while len(R) < n:
        u = t + .08; b = Z(u)
        if a * b < 0:
            x, y, fx = t, u, a
            for _ in range(48):
                m = (x + y) / 2; fm = Z(m)
                if fx * fm <= 0: y = m
                else: x, fx = m, fm
            R.append((x + y) / 2)
        t, a = u, b
    return R
def Ei(z):
    if abs(z) < 24:
        s, t = 0, 1
        for k in range(1, 140): t *= z / k; s += t / k
        return 0.5772156649015329 + cmath.log(z) + s
    s, t = 1, 1
    for k in range(1, 40):
        u = t * k / z
        if abs(u) > abs(t): break
        t = u; s += t
    return cmath.exp(z) / z * s + (1j * math.pi * (1 if z.imag > 0 else -1) if z.imag else 0)
MU = {1: 1, 2: -1, 3: -1, 5: -1, 6: 1, 7: -1, 10: 1, 11: -1, 13: -1, 14: 1, 15: 1, 17: -1, 19: -1, 21: 1, 22: 1, 23: -1, 26: 1, 29: -1, 30: -1}
def R(x):
    """Fonction de Riemann, série de Gram."""
    L = math.log(x); s, t = 1, 1
    for k in range(1, 120): t *= L / k; s += t / (k * zeta(complex(k + 1)).real)
    return s
def onde(x, g):
    """Ce que retire une paire de zéros 1/2 ± i g."""
    L = math.log(x); return 2 * sum(m / n * Ei(complex(.5, g) * L / n) for n, m in MU.items() if L / n > .25).real
def premiers(n):
    c = bytearray([1]) * (n + 1); c[0:2] = b'\0\0'
    for i in range(2, int(n**.5) + 1):
        if c[i]: c[i*i::i] = bytearray(len(c[i*i::i]))
    return [i for i in range(n + 1) if c[i]]
def li(x): return Ei(complex(math.log(x))).real
if __name__ == '__main__':
    G = zeros(200); json.dump(G, open('zeros.json', 'w')); print('zéros', [round(g, 6) for g in G[:10]], len(G), round(G[-1], 4))
    print('zeta(2)', zeta(2+0j).real, math.pi**2/6, 'zeta(-2)', abs(zeta(-2+0j)), 'zeta(1/2)', zeta(.5+0j).real)
    P = premiers(10**6)
    for x in (10, 100, 1000, 10**4, 10**5, 10**6): n = sum(p <= x for p in P); print(x, 'pi', n, 'x/ln', round(x/math.log(x), 1), 'li', round(li(x), 1), 'Li2', round(li(x) - li(2), 1), 'R', round(R(x), 1))
    for x in (30.5, 50.5, 100.5): n = sum(p <= x for p in P); print(x, n, [round(R(x) - sum(onde(x, g) for g in G[:k]), 2) for k in (0, 1, 5, 10, 50, 200)])
