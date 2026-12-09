from copy import deepcopy
from datetime import date, timedelta
from hypothesis import given, settings, strategies as st
from livestock import Herd, NotSellableError


@settings(max_examples=200, derandomize=True, deadline=None)
@given(st.dates(min_value=date(2020, 1, 1), max_value=date(2034, 12, 31)), st.integers(min_value=0, max_value=365))
def test_sale_withdrawal(treatment_date, days):
    herd = Herd()
    herd.add_animal('A100')
    herd.record_treatment('A100', treatment_date, 'Drug A', days)
    clearance = treatment_date + timedelta(days=days)
    if days > 0:
        early = clearance - timedelta(days=1)
        before = deepcopy(herd._animals)
        assert not herd.is_sellable('A100', early)
        try:
            herd.record_sale('A100', early)
        except NotSellableError:
            assert herd._animals == before
        else:
            raise AssertionError('Sale accepted inside withdrawal period')
    assert herd.is_sellable('A100', clearance)
    herd.record_sale('A100', clearance)
    assert not herd.is_sellable('A100', clearance)
