from livestock import Herd
from datetime import date

herd = Herd()
herd.add_animal("A100")

herd.record_treatment("A100", date(2035, 12, 31), "Drug A", 10)

print("Sellable January 9:", herd.is_sellable("A100", date(2036, 1, 9)))
print("Sellable January 10:", herd.is_sellable("A100", date(2036, 1, 10)))
