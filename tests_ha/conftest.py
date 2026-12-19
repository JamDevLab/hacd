import sys
from pathlib import Path

import pytest

pytest_plugins = "pytest_homeassistant_custom_component"

ROOT = str(Path(__file__).parent.parent)


@pytest.fixture(autouse=True)
def _custom_integrations(hass, enable_custom_integrations):
    # The plugin ships its own `custom_components` test package that would hide ours.
    if ROOT not in sys.path[:1]:
        sys.path.insert(0, ROOT)
    sys.modules.pop("custom_components", None)
    yield
