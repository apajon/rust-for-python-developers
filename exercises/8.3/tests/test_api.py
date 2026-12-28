import pytest
import atelier_native as native


def test_module():
    assert native.LESSON == "8.3"


def test_text():
    for s in ["Aé", "e\u0301", "🤖", ""]:
        assert native.byte_count(s) == len(s.encode("utf-8"))


def test_input_preserved():
    xs = [1.0, 2.0]
    out = native.scale(xs, -2.0)
    assert out == [-2.0, -4.0]
    assert out is not xs
    assert xs == [1.0, 2.0]
    assert native.scale([], 2) == []


def test_mixed():
    with pytest.raises(TypeError):
        native.scale([1.0, "2"], 3)
