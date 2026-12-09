from datetime import date
from statistics import median
from time import perf_counter
from livestock import Herd

build_times, query_times = [], []
for trial in range(5):
    start = perf_counter()
    herd = Herd()
    for i in range(500):
        tag = f'A{i}'
        herd.add_animal(tag)
        for day in range(1, 21):
            herd.record_treatment(tag, date(2026, 3, day), 'Drug', 5)
    build_times.append((perf_counter() - start) * 1000)
    start = perf_counter()
    accepted = sum(herd.is_sellable(f'A{i}', day) for day in (date(2026, 3, 10), date(2026, 4, 1)) for i in range(500))
    query_times.append((perf_counter() - start) * 1000)
    assert accepted == 500
    print(f'Trial {trial+1}: build_ms={build_times[-1]:.3f}, query_ms={query_times[-1]:.3f}, sellable={accepted}/1000')
print(f'Median build_ms={median(build_times):.3f}, median query_ms={median(query_times):.3f}')
