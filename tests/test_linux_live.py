"""Linux Live, tested without hardware, credentials or hosted providers."""

import asyncio
from dataclasses import replace
from unittest.mock import AsyncMock

import pytest

from freefall.config import Config
from freefall.elements import ElementTable
from freefall.live.agent import live_prompt
from freefall.live.fake import FakeLiveBackend
from freefall.live.openai import OpenAIRealtimeBackend
from freefall.live.resolve import Found, background_line, control_identity
from freefall.server.session import Session

BUTTON = dict(role="button", title="Preview", id="preview", x=10, y=20, w=40, h=10)


def test_linux_keyboard_prompt():
    assert "Linux desktop" in live_prompt("linux")
    assert "ctrl+a" in live_prompt("linux")
    assert "cmd+a" in live_prompt("macos")
    assert "ctrl+a" in live_prompt("windows")


@pytest.mark.parametrize("speak", [False, True])
def test_linux_live_discloses_services_and_negotiates_speech(monkeypatch, speak):
    async def run():
        s = Session(Config(provider="fake:demo", decider="local", grounder="", live_provider="fake:fixture"))
        s.emit = AsyncMock()
        s.owner = True
        backend = FakeLiveBackend()
        backend.speak = not speak
        monkeypatch.setattr("freefall.live.make_backend", lambda *args, **kw: backend)
        old_connect = backend.connect

        async def connect(system, tools):
            assert "Linux desktop" in system
            assert backend.speak == speak
            model = OpenAIRealtimeBackend(api_key="test", speak=backend.speak)
            modalities = model.session_update(system, tools)["session"]["output_modalities"]
            assert modalities == (["audio"] if speak else ["text"])
            await old_connect(system, tools)

        backend.connect = connect
        try:
            await s.create({"platform": "linux", "capabilities": ["live"]})
            created = s.emit.await_args_list[0].kwargs
            assert created["live_provider"] == "fake:fixture" and created["grounder"] == ""
            await s.live_start(speak=speak)
            assert s.live is not None
        finally:
            await s.close()

    asyncio.run(run())


def test_linux_background_matches_one_fresh_enabled_control():
    f = Found(30, 25, "button 'Preview'", "ax", 0, control=control_identity(BUTTON))
    table = ElementTable("fresh", 1, 100, 100, {3: BUTTON})
    assert background_line(f, table) == "press #3"
    assert background_line(f, None) is None
    assert background_line(replace(f, via="grounder:test"), table) is None
    for change in ({"title": "Delete"}, {"x": 12}, {"enabled": False}, {"id": "new"}, {"dialog": "Confirm"}):
        assert background_line(f, replace(table, elements={3: BUTTON | change})) is None
    assert background_line(f, replace(table, elements={3: BUTTON, 4: BUTTON})) is None


def test_background_rejects_raw_coordinates_even_after_find():
    async def run():
        s = Session(Config(provider="fake:demo", decider="local", grounder="", live_provider="fake:fixture"))
        s.owner = True
        s.emit = AsyncMock()
        s.platform, s.mode, s.target_app = "linux", "background", "Example"
        s.capabilities = {"ax.query"}
        s.ax_query = AsyncMock(return_value=[BUTTON])
        s.live_act = AsyncMock(return_value=["press #3 (ok)"])
        try:
            await s.live_start()
            agent = s.live
            ok = await agent.tool_act(['click @"Preview button"'])
            assert ok["ok"]
            assert s.live_act.await_args.kwargs["target"].control == control_identity(BUTTON)
            assert not (await agent.tool_act(["click 30 25"]))["ok"]
            assert not (await agent.tool_act(['double @"Preview button"']))["ok"]
            assert s.live_act.await_count == 1
        finally:
            await s.close()

    asyncio.run(run())
