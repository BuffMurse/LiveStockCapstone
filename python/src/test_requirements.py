from livestock import Herd, LivestockError
from datetime import date

def rejected(operation, *args):
    try:
        operation(*args)
    except LivestockError:
        return True
    return False

herd = Herd()
herd.add_animal("A100")

# 1. Animal tags
assert rejected(herd.add_animal, "a100")
assert rejected(herd.add_animal, "")
assert rejected(herd.add_animal, "A-100")
print("PASS: Animal tag validation")

# 2. Unknown animals
assert rejected(herd.record_death, "B200", date(2026, 3, 1))
print("PASS: Unknown animal validation")

# 3. Weight limits
herd.record_weigh_in("A100", date(2026, 3, 1), 1)
herd.record_weigh_in("A100", date(2026, 3, 1), 3000)

assert rejected(herd.record_weigh_in, "A100", date(2026, 3, 1), 0)
assert rejected(herd.record_weigh_in, "A100", date(2026, 3, 1), 3001)
print("PASS: Weight limits")

# 4. Withdrawal limits
assert rejected(herd.record_treatment,
                "A100", date(2026, 3, 2), "Drug A", 366)
print("PASS: Withdrawal limits")

# 5. Overlapping treatments
herd.record_treatment("A100", date(2026, 3, 2), "Drug A", 18)
herd.record_treatment("A100", date(2026, 3, 5), "Drug B", 5)

assert not herd.is_sellable("A100", date(2026, 3, 19))
assert herd.is_sellable("A100", date(2026, 3, 20))
print("PASS: Overlapping treatments")

# 6. Sale restrictions
assert rejected(herd.record_sale, "A100", date(2026, 3, 19))

herd.record_sale("A100", date(2026, 3, 20))

assert not herd.is_sellable("A100", date(2026, 3, 21))
assert rejected(herd.record_sale, "A100", date(2026, 3, 21))
print("PASS: Sale restrictions")

# 7. Conflicting events
assert rejected(herd.record_death, "A100", date(2026, 3, 21))
assert rejected(herd.record_weigh_in,
                "A100", date(2026, 3, 21), 850)
print("PASS: Conflicting events")

# 8. Backdated treatments
assert rejected(herd.record_treatment,
                "A100", date(2026, 3, 15), "Drug C", 28)
print("PASS: Conflicting backdated treatment")

# 9. Death records
herd.add_animal("B200")
herd.record_weigh_in("B200", date(2026, 5, 10), 640)

assert rejected(herd.record_death, "B200", date(2026, 5, 9))
herd.record_death("B200", date(2026, 5, 12))

assert not herd.is_sellable("B200", date(2026, 5, 13))
print("PASS: Death records")

# 10. Herd capacity
large_herd = Herd()

for i in range(500):
    large_herd.add_animal(f"A{i}")

assert rejected(large_herd.add_animal, "A500")
print("PASS: Maximum herd capacity")

# 11. Leap year calculation
leap_herd = Herd()
leap_herd.add_animal("C300")
leap_herd.record_treatment("C300", date(2024, 2, 28), "Drug A", 2)

assert not leap_herd.is_sellable("C300", date(2024, 2, 29))
assert leap_herd.is_sellable("C300", date(2024, 3, 1))
print("PASS: Leap year calculation")

print("All 11 requirement groups passed.")