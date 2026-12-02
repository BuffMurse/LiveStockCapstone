from livestock import Herd
from datetime import date

herd = Herd()
herd.add_animal("A100")

herd.record_treatment("A100", date(2026, 3, 2), "Drug A", 18)
herd.record_treatment("A100", date(2026, 3, 5), "Drug B", 5)

animal = herd._animals["A100"]

def check_treatments(sale_date):
    for treatment in animal.treatments:
        print("Checking:", treatment.drug)
        yield sale_date >= treatment.clearance_date

print("March 19:")
print("Sellable:", all(check_treatments(date(2026, 3, 19))))

print("\nMarch 20:")
print("Sellable:", all(check_treatments(date(2026, 3, 20))))