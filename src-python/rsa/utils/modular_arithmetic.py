def mod_inv(a: int, m: int) -> int:
    """
    Returns the modular inverse of a number, computed with the Extended Euclidean
    Algorithm.

    Args:
        a (int): The input number.
        m (int): The number to mod by.
    Returns:
        int: x such that (a * x) % m == 1, in the range [0, m).
    Raises:
        ValueError: If a and m are not relatively prime.
    """
    u1, u3 = 1, a
    v1, v3 = 0, m
    while v3 != 0:
        q = u3 // v3
        u1, v1 = v1, u1 - q * v1
        u3, v3 = v3, u3 - q * v3

    # u3 is now gcd(a, m); there is no inverse unless it is 1
    if u3 != 1:
        raise ValueError(f"No mod inverse for {a} (mod {m})")
    return u1 % m
