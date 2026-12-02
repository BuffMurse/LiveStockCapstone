from livestock import Herd, LivestockError
from datetime import date

herd = Herd()
herd.add_animal("A100")

weights = [850, "850", 850.5, True, -10, 0, 3001]

for weight in weights:
    try:
        herd.record_weigh_in("A100", date(2026, 3, 1), weight)
        print(f"ACCEPTED: {weight!r}")
    except LivestockError as error:
        print(f"REJECTED: {weight!r}: {error}")