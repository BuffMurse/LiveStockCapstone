from livestock import Herd
from datetime import date

herd = Herd()
herd.add_animal("A100")

animal1 = herd._animals["A100"]
animal2 = herd._animals["A100"]

print("Same object:", animal1 is animal2)
print("Weigh-ins before:", len(animal2.weigh_ins))

herd.record_weigh_in("A100", date(2026, 3, 1), 850)

print("Weigh-ins after:", len(animal2.weigh_ins))

animal1.weigh_ins.clear()

print("Weigh-ins after clearing:", len(animal2.weigh_ins))