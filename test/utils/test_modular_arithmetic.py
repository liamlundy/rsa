import pytest
from rsa.utils.modular_arithmetic import mod_inv


class TestModInv:
    def test_mod_inv(self):
        assert mod_inv(3, 11) == 4
        assert mod_inv(10, 17) == 12
        for a, m in [(3, 11), (7, 40), (65537, 3233 * 3120), (17, 3120)]:
            inv = mod_inv(a, m)
            assert 0 <= inv < m
            assert (a * inv) % m == 1

    def test_mod_inv_not_coprime(self):
        with pytest.raises(ValueError):
            mod_inv(6, 9)
