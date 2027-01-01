class _datetime_:
    class timedelta:
        def __init__(self, days=0, seconds=0, microseconds=0, milliseconds=0, minutes=0, hours=0, weeks=0):
            t = round((((weeks * 7 + days) * 24 + hours) * 60 + minutes) * 60000000 + seconds * 1000000 + milliseconds * 1000 + microseconds)
            self.days, t = divmod(t, 86400000000)
            self.seconds, self.microseconds = divmod(t, 1000000)
        def total_seconds(self):
            return self.days * 86400 + self.seconds + self.microseconds / 1000000
        def __str__(self):
            m, s = divmod(self.seconds, 60)
            h, m = divmod(m, 60)
            r = f"{h}:{m:02d}:{s:02d}" + (f".{self.microseconds:06d}" if self.microseconds else "")
            return (f"{self.days} day{'' if abs(self.days) == 1 else 's'}, " if self.days else "") + r
        def __repr__(self):
            l = [f"{n}={getattr(self, n)}" for n in ("days", "seconds", "microseconds") if getattr(self, n)]
            return f"datetime.timedelta({', '.join(l) or 0})"
        def _de(t):
            return _datetime_.timedelta(seconds=t)
        def __add__(self, autre):
            return autre + self if isinstance(autre, _datetime_.date) else _datetime_.timedelta._de(self.total_seconds() + autre.total_seconds())
        def __sub__(self, autre):
            return _datetime_.timedelta._de(self.total_seconds() - autre.total_seconds())
        def __neg__(self):
            return _datetime_.timedelta._de(-self.total_seconds())
        def __abs__(self):
            return _datetime_.timedelta._de(abs(self.total_seconds()))
        def __mul__(self, k):
            return _datetime_.timedelta._de(self.total_seconds() * k)
        def __rmul__(self, k):
            return self * k
        def __truediv__(self, k):
            return self.total_seconds() / k.total_seconds() if isinstance(k, _datetime_.timedelta) else _datetime_.timedelta._de(self.total_seconds() / k)
        def __eq__(self, autre):
            return isinstance(autre, _datetime_.timedelta) and self.total_seconds() == autre.total_seconds()
        def __lt__(self, autre):
            return self.total_seconds() < autre.total_seconds()
        def __le__(self, autre):
            return self.total_seconds() <= autre.total_seconds()
        def __gt__(self, autre):
            return self.total_seconds() > autre.total_seconds()
        def __ge__(self, autre):
            return self.total_seconds() >= autre.total_seconds()
        def __bool__(self):
            return self.total_seconds() != 0
        def __hash__(self):
            return hash(self.total_seconds())

    class date:
        def __init__(self, year, month, day):
            longs = [31, 29 if year % 4 == 0 and (year % 100 != 0 or year % 400 == 0) else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
            if not 1 <= month <= 12:
                raise ValueError("month must be in 1..12")
            if not 1 <= day <= longs[month - 1]:
                raise ValueError("day is out of range for month")
            self.year, self.month, self.day = year, month, day
        def toordinal(self):
            a, m = (self.year - 1, self.month + 12) if self.month < 3 else (self.year, self.month)
            return 365 * a + a // 4 - a // 100 + a // 400 + (153 * (m - 3) + 2) // 5 + self.day - 306
        def fromordinal(n):
            z = n + 305
            siecle = (4 * z + 3) // 146097
            r = z - 146097 * siecle // 4
            a = (4 * r + 3) // 1461
            j = r - 1461 * a // 4
            m = (5 * j + 2) // 153
            return _datetime_.date(100 * siecle + a + (1 if m >= 10 else 0), m + 3 if m < 10 else m - 9, j - (153 * m + 2) // 5 + 1)
        def weekday(self):
            return (self.toordinal() + 6) % 7
        def isoweekday(self):
            return self.weekday() + 1
        def replace(self, year=None, month=None, day=None):
            return _datetime_.date(year or self.year, month or self.month, day or self.day)
        def isoformat(self):
            return f"{self.year:04d}-{self.month:02d}-{self.day:02d}"
        def __str__(self):
            return self.isoformat()
        def __repr__(self):
            return f"datetime.date({self.year}, {self.month}, {self.day})"
        def strftime(self, forme):
            for k, v in (("%Y", f"{self.year:04d}"), ("%m", f"{self.month:02d}"), ("%d", f"{self.day:02d}"), ("%y", f"{self.year % 100:02d}")):
                forme = forme.replace(k, v)
            return forme
        def __add__(self, d):
            return _datetime_.date.fromordinal(self.toordinal() + d.days)
        def __radd__(self, d):
            return self + d
        def __sub__(self, d):
            return _datetime_.timedelta(days=self.toordinal() - d.toordinal()) if isinstance(d, _datetime_.date) else _datetime_.date.fromordinal(self.toordinal() - d.days)
        def __eq__(self, d):
            return isinstance(d, _datetime_.date) and self.toordinal() == d.toordinal()
        def __lt__(self, d):
            return self.toordinal() < d.toordinal()
        def __le__(self, d):
            return self.toordinal() <= d.toordinal()
        def __gt__(self, d):
            return self.toordinal() > d.toordinal()
        def __ge__(self, d):
            return self.toordinal() >= d.toordinal()
        def __hash__(self):
            return self.toordinal()
