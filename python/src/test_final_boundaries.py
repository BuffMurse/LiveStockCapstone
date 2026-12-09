"""Additional requirement checks; run without Python -O."""
from copy import deepcopy
from datetime import date, timedelta
from livestock import Herd, LivestockError, SaleConflictError


def rejects_unchanged(herd, operation, *args, error=LivestockError):
    before = deepcopy(herd._animals)
    try:
        operation(*args)
    except error:
        assert herd._animals == before, 'Rejected operation changed state'
    else:
        raise AssertionError(f'Unexpected acceptance: {operation.__name__} {args}')


def d(day):
    return date(2026, 3, day)


h = Herd()
h.add_animal('A')
h.add_animal('B' * 15)
for tag in ('', 'C' * 16, 'A-1', 'a'):
    rejects_unchanged(h, h.add_animal, tag)
rejects_unchanged(h, h.record_death, 'Missing', d(1))
print('PASS R1/R9: tag boundaries, invalid tags, duplicate and unknown animal')

for name in ('', 'D' * 51):
    rejects_unchanged(h, h.record_treatment, 'A', d(1), name, 0)
for days in (-1, 366):
    rejects_unchanged(h, h.record_treatment, 'A', d(1), 'Drug', days)
h.record_treatment('A', d(1), 'D', 0)
h.record_treatment('A', d(2), 'D' * 50, 365)
a = h._animals['A']
assert [(t.date, t.drug, t.withdrawal_days) for t in a.treatments] == [(d(1), 'D', 0), (d(2), 'D' * 50, 365)]
assert not h.is_sellable('A', d(2) + timedelta(days=364))
assert h.is_sellable('A', d(2) + timedelta(days=365))
print('PASS R2/R3/R4/R5: stored treatment fields and withdrawal/name boundaries')

for weight in (0, 3001):
    rejects_unchanged(h, h.record_weigh_in, 'A', d(1), weight)
for invalid_date in (date(2019, 12, 31), date(2036, 1, 1)):
    rejects_unchanged(h, h.record_weigh_in, 'A', invalid_date, 1)
h.record_weigh_in('A', date(2020, 1, 1), 1)
h.record_weigh_in('A', date(2035, 12, 31), 3000)
assert [(w.date, w.weight_lb) for w in a.weigh_ins] == [(date(2020, 1, 1), 1), (date(2035, 12, 31), 3000)]
print('PASS input limits: weight and event-date endpoints; invalid state unchanged')

h = Herd(); h.add_animal('A'); h.add_animal('B')
h.record_treatment('A', d(2), 'Drug A', 18)
h.record_treatment('A', d(5), 'Drug B', 5)
rejects_unchanged(h, h.record_sale, 'A', d(19))
h.record_sale('A', d(20))
assert h._animals['A'].exit.date == d(20)
rejects_unchanged(h, h.record_treatment, 'A', d(15), 'Drug C', 28, error=SaleConflictError)
rejects_unchanged(h, h.record_weigh_in, 'A', d(21), 850)
rejects_unchanged(h, h.record_death, 'A', d(21))
rejects_unchanged(h, h.record_sale, 'A', d(21))
assert not h.is_sellable('A', d(21))
print('PASS R6/R7/R8/R10/R12: sale and conflict rejection preserve state')

h.record_weigh_in('B', d(10), 640)
rejects_unchanged(h, h.record_sale, 'B', d(9))
rejects_unchanged(h, h.record_death, 'B', d(9))
print('OBSERVATION: sellable before later weigh-in:', h.is_sellable('B', d(9)))
h.record_death('B', d(12))
assert h._animals['B'].exit.date == d(12)
rejects_unchanged(h, h.record_death, 'B', d(13))
rejects_unchanged(h, h.record_sale, 'B', d(13))
rejects_unchanged(h, h.record_treatment, 'B', d(13), 'Drug', 0)
rejects_unchanged(h, h.record_weigh_in, 'B', d(13), 850)
assert not h.is_sellable('B', d(13))
print('PASS R2/R7/R10/R11/R12: death, chronology, duplicate exit and unchanged state')

h = Herd()
for i in range(500): h.add_animal(f'A{i}')
rejects_unchanged(h, h.add_animal, 'A500')
assert len(h._animals) == 500
print('PASS herd capacity: 500 accepted, 501st rejected without mutation')
print('All supplemental Python groups passed.')
