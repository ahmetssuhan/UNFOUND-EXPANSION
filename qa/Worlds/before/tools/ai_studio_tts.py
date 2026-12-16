#!/usr/bin/env python3
"""UNFOUND Gemini 3.8 Flash TTS generator (Phase 1 auditions + Phase 2 full batch).

Reads GEMINI_API_KEY from the environment or workspace .env file (never logs it).
Writes 24 kHz mono 16-bit PCM WAV files returned by Gemini 3.8 Flash TTS.
"""

from __future__ import annotations

import argparse
import base64
import concurrent.futures
import json
import os
import pathlib
import sys
import threading
import time
import urllib.error
import urllib.request
import wave
from dataclasses import dataclass
from typing import Sequence

import numpy as np
from google import genai


ROOT = pathlib.Path(__file__).resolve().parent.parent
LOCAL_BASE = pathlib.Path(os.environ.get("LOCALAPPDATA") or str(ROOT)) / "UNFOUND-Expansion"
DEFAULT_OUT_DIR = LOCAL_BASE / "art_inbox" / "voice"
DEFAULT_AUDITION_DIR = DEFAULT_OUT_DIR / "audition"
REGISTRY_PATH = DEFAULT_AUDITION_DIR / "voices_registry.json"
MODEL_ID = "gemini-3.8-flash-tts"

BOY_CUSTOM_VOICE_SPEC = {
    "model": MODEL_ID,
    "type": "prompted",
    "display_name": "UNFOUND Protagonist Soft",
    "gender": "male",
    "language_code": "en-US",
    "prompted": {
        "input": (
            "A young man in his early 20s with a soft, gentle, slightly breathy "
            "and slightly hoarse youthful voice and a natural American English "
            "accent. Speaks quietly and reflectively for an atmospheric indie "
            "game monologue, calm and understated."
        )
    },
}


@dataclass(frozen=True)
class Segment:
    text: str
    style: str


@dataclass(frozen=True)
class VoiceLine:
    id: str
    speaker: str  # "boy" or "mother"
    context: str
    tr: str
    segments: tuple[Segment, ...]


def s(text: str, style: str) -> Segment:
    return Segment(text=text, style=style)


LINES: tuple[VoiceLine, ...] = (
    # PART 1 — OWNER'S LINES
    VoiceLine(
        "VL-001", "boy",
        "Title screen / first moment after the departure, alone in a huge world",
        "Sevebildiklerim ve sevemediklerim, beni asla bulamayacaklar.",
        (s(
            "The ones I managed to love... <short pause> and the ones I never could... none of them will ever find me.",
            "slow, quiet, speaking to himself at night, calm with deep sadness underneath, trailing almost into a whisper on the last words, understated and natural",
        ),),
    ),
    VoiceLine(
        "VL-002", "mother",
        "Room Zero, the mother calls from the kitchen",
        "Oğlum yemek hazır! Soğutma.",
        (s(
            "Son, dinner's ready! Don't let it get cold!",
            "warm, gentle, innocent and loving, calling from another room down the hallway, slightly raised voice so it carries, sweet, pure, cheerful and ordinary, with a tender smile",
        ),),
    ),
    VoiceLine(
        "VL-003", "boy",
        "Looking at the portrait of the girl he loved",
        "Oysa ne mutlu bir son karşılaşmaydı.",
        (s(
            "And yet... <breath> what a happy last meeting it was.",
            "very soft, nostalgic sad smile, remembering something beautiful that can never come back",
        ),),
    ),
    VoiceLine(
        "VL-004", "boy",
        "Arriving at a sports park (bars, outdoor gym)",
        "Tanıştığımız gün bu dünyalar kadar eşsizdi.",
        (s(
            "The day we met... was as one of a kind as all these worlds.",
            "quiet, nostalgic warmth, almost smiling, recognising a place that reminds him of someone, slow and gentle",
        ),),
    ),
    VoiceLine(
        "VL-005", "boy",
        "The first world that feels peaceful (calm weather, no threat, after many worlds)",
        "Burada... Burada kaybolmuş gibi değil, sanki ait olduğum yerdeymiş gibi hissediyorum. Üzgünüm anne, yemeğim soğuyacak!",
        (
            s(
                "Here... <long pause> Here I don't feel lost. It feels like I'm exactly where I belong.",
                "slow, surprised and peaceful, almost relieved",
            ),
            s(
                "<short pause> Sorry, Mom... <chuckle> my dinner's going to get cold.",
                "lighter, small guilty chuckle with a crack of sadness at the end",
            ),
        ),
    ),
    VoiceLine(
        "VL-006", "boy",
        "His phone battery dies (Version B — no 'home' rule)",
        "Hay aksi! Şarj aletimi evde unuttum.",
        (s(
            "<sigh> Oh, come on! I left my charger in my room. <chuckle>",
            "sudden comic frustration, annoyed at a small problem, tired little laugh at the end",
        ),),
    ),
    VoiceLine(
        "VL-006_alt_home", "boy",
        "His phone battery dies (Version A — literal)",
        "Hay aksi! Şarj aletimi evde unuttum.",
        (s(
            "<sigh> Oh, come on! I left my charger at home. <chuckle>",
            "sudden comic frustration, annoyed at a small problem, tired little laugh at the end",
        ),),
    ),

    # PART 2 — Room Zero echoes and the departure (VL-007 .. VL-014)
    VoiceLine(
        "VL-007", "boy",
        "Hearing the clock tick 16:44 in another world",
        "Saat yine 16:44. Zaman benimle mi dalga geçiyor?",
        (s(
            "It's 16:44 again... <chuckle> Is time making fun of me?",
            "tired and half amused, quiet, dry little laugh",
        ),),
    ),
    VoiceLine(
        "VL-008", "boy",
        "Seeing a toy robot like his",
        "Benim robotum da tam böyle bakardı. Sanki her şeyi biliyormuş gibi.",
        (s(
            "My robot used to look at me just like that... like it knew everything.",
            "soft, fond, small smile, slightly childlike",
        ),),
    ),
    VoiceLine(
        "VL-009", "boy",
        "Seeing a striped blanket",
        "Aynı çizgiler. Ama koku aynı değil.",
        (s(
            "Same stripes... but it doesn't smell the same.",
            "near whisper, slow, slight catch in the throat on smell",
        ),),
    ),
    VoiceLine(
        "VL-010", "boy",
        "A desk lamp left on in an empty room",
        "Biri bu lambayı benim için açık bırakmış gibi.",
        (s(
            "It's like someone left this lamp on... for me.",
            "quiet, hopeful for a second then doubting, slow",
        ),),
    ),
    VoiceLine(
        "VL-011", "boy",
        "Opening a wardrobe in another world",
        "Her dolap bir kapı artık. Kıyafetlerim nerede kaldı peki?",
        (s(
            "Every wardrobe is a door now... So where did my clothes go? <chuckle>",
            "light, tired humour, short laugh at the end",
        ),),
    ),
    VoiceLine(
        "VL-012", "boy",
        "Hearing a bird like the one outside his window",
        "Penceremin önündeki kuş... sen de mi kayboldun?",
        (s(
            "The bird from my window... did you get lost too?",
            "gentle, talking softly to the bird, warm and a little sad",
        ),),
    ),
    VoiceLine(
        "VL-013", "boy",
        "Smelling food in a city",
        "Bir yerlerde biri yemek yapıyor. Midem bunu hatırlıyor.",
        (s(
            "Somewhere, someone is cooking... My stomach remembers this.",
            "slow, nostalgic, small sad smile",
        ),),
    ),
    VoiceLine(
        "VL-014", "boy",
        "Remembering the departure",
        "Sadece bir adım attım. Bir adım bu kadar uzağa götürmemeliydi.",
        (s(
            "I only took one step... <short pause> One step shouldn't take you this far.",
            "quiet and serious, regret in the voice",
        ),),
    ),

    # The girl he loved — portraits, memories (VL-015 .. VL-024)
    VoiceLine(
        "VL-015", "boy",
        "A second portrait of her in another world",
        "Her evrende bir resmin var. Ama hiçbirinde sen yoksun.",
        (s(
            "There's a picture of you in every universe... but you're not in any of them.",
            "very soft, aching, slow, last words barely audible",
        ),),
    ),
    VoiceLine(
        "VL-016", "boy",
        "Portrait where she looks older",
        "Burada büyümüşsün. Bensiz.",
        (s(
            "You grew up here... <long pause> without me.",
            "quiet shock turning into sadness",
        ),),
    ),
    VoiceLine(
        "VL-017", "boy",
        "Portrait where she is laughing",
        "Hâlâ aynı gülüyorsun. Bunu bilmek yetiyor.",
        (s(
            "You still laugh the same way... Knowing that is enough.",
            "warm, wet smile in the voice, gentle",
        ),),
    ),
    VoiceLine(
        "VL-018", "boy",
        "A bench in a park",
        "Bu bankta oturmuştuk. Ya da başka bir evrendeki ben oturmuştu.",
        (s(
            "We sat on this bench... or another me did, in another universe.",
            "slow, confused and tender, tiny self-deprecating laugh",
        ),),
    ),
    VoiceLine(
        "VL-019", "boy",
        "Hearing a song in a café",
        "Bu şarkıyı sen sevmiştin. Ben de sırf o yüzden sevmiştim.",
        (s(
            "You loved this song... and I loved it only because of you.",
            "soft, nostalgic, slightly embarrassed, warm",
        ),),
    ),
    VoiceLine(
        "VL-020", "boy",
        "Walking alone at sunset",
        "Gün batımları seni hatırlatıyor. Belki de her şey seni hatırlatıyor.",
        (s(
            "Sunsets remind me of you... Maybe everything does.",
            "calm and quiet, sad but accepting, slow",
        ),),
    ),
    VoiceLine(
        "VL-021", "boy",
        "Seeing a couple in a crowd",
        "Birbirlerine öyle bakıyorlar ki... Biz de öyle bakmış mıydık?",
        (s(
            "The way they look at each other... <short pause> Did we ever look like that?",
            "soft wondering voice, wistful",
        ),),
    ),
    VoiceLine(
        "VL-022", "boy",
        "A letter on a table (invented writing)",
        "Okuyamıyorum. Ama sanki sana yazılmış gibi.",
        (s(
            "I can't read it... but it feels like it was written to you.",
            "quiet, puzzled and tender",
        ),),
    ),
    VoiceLine(
        "VL-023", "boy",
        "Remembering their last goodbye",
        "Son vedamızda hiçbir şey söylememiştim. Şimdi her şeyi söylüyorum, kimse duymuyor.",
        (s(
            "I didn't say anything at our last goodbye... Now I'm saying everything, and no one can hear.",
            "slow, lump in the throat, second sentence quieter and more broken",
        ),),
    ),
    VoiceLine(
        "VL-024", "boy",
        "Seeing her name on a shop sign (an invented word that looks like it)",
        "Bir an senin adını okudum sandım. Kalbim bunu yapmayı bırakmıyor.",
        (s(
            "<chuckle> For a second I thought I read your name... My heart won't stop doing that.",
            "small breathless laugh then softer",
        ),),
    ),

    # Sports parks, training, his body (VL-025 .. VL-030)
    VoiceLine(
        "VL-025", "boy",
        "Hanging from a pull-up bar",
        "Barlar her evrende aynı. En azından bir şey değişmiyor.",
        (s(
            "Bars are the same in every universe... <chuckle> At least something doesn't change.",
            "slightly out of breath as if hanging from a bar, relieved little laugh",
        ),),
    ),
    VoiceLine(
        "VL-026", "boy",
        "Doing a hard hold",
        "Kollarım yanıyor. İyi. Bir şey hissediyorum demek.",
        (s(
            "My arms are burning... Good. That means I'm still feeling something. <exhales>",
            "clenched effort, short breaths, then small satisfied exhale",
        ),),
    ),
    VoiceLine(
        "VL-027", "boy",
        "An empty sports park at night",
        "Gece parkı bomboş. Herkes uyuyor, ben hâlâ antrenmandayım.",
        (s(
            "The park is empty at night... Everyone's asleep, and I'm still training.",
            "quiet, calm and slightly proud, slight smile",
        ),),
    ),
    VoiceLine(
        "VL-028", "boy",
        "Watching kids play football",
        "Ben de böyle koşardım. Nereye koştuğumu bilmeden.",
        (s(
            "I used to run like that... without knowing where I was running to.",
            "warm and nostalgic, slow",
        ),),
    ),
    VoiceLine(
        "VL-029", "boy",
        "Running through a city",
        "Ne kadar hızlı koşarsam koşayım, aynı yere varıyorum: hiçbir yere.",
        (s(
            "No matter how fast I run, I end up in the same place... nowhere.",
            "slightly out of breath, half laughing, half sad",
        ),),
    ),
    VoiceLine(
        "VL-030", "boy",
        "Resting on a bench after running",
        "Biraz dinlenebilirim. Evrenler kaçmıyor ya.",
        (s(
            "<breath> I can rest a bit... It's not like the universes are going anywhere.",
            "relaxed and tired, light humour",
        ),),
    ),

    # Cities with people who can't see him (VL-031 .. VL-040)
    VoiceLine(
        "VL-031", "boy",
        "Someone almost bumps into him",
        "Pardon... Sanırım beni yine görmedi.",
        (s(
            "Sorry... <short pause> I guess they didn't see me again.",
            "polite at first, then quieter and sadder after a pause",
        ),),
    ),
    VoiceLine(
        "VL-032", "boy",
        "A crowded metro",
        "Bu kadar insanın içinde bu kadar yalnız olmak bir yetenek olmalı.",
        (s(
            "Being this alone in a crowd this big must be some kind of talent. <chuckle>",
            "dry and ironic, tired little laugh at the end",
        ),),
    ),
    VoiceLine(
        "VL-033", "boy",
        "A street musician",
        "Kimse dinlemiyor onu. Ben dinliyorum. Ödeşiyoruz.",
        (s(
            "Nobody's listening to him... I'm listening. We're even.",
            "soft, gentle humour and warmth",
        ),),
    ),
    VoiceLine(
        "VL-034", "boy",
        "A child waves at something behind him",
        "Bana el sallamadı. Ama keşke sallasaydı.",
        (s(
            "She wasn't waving at me... but I wish she was.",
            "quiet, small hopeful moment collapsing, slow",
        ),),
    ),
    VoiceLine(
        "VL-035", "boy",
        "Rain in the city",
        "Yağmur herkese aynı yağıyor. Bana bile.",
        (s(
            "The rain falls on everyone the same... even on me.",
            "calm, almost comforted, soft",
        ),),
    ),
    VoiceLine(
        "VL-036", "boy",
        "A cat follows him",
        "Sen görüyorsun beni, değil mi? Tamam, beraber yürüyelim.",
        (s(
            "You can see me, can't you? <chuckle> Okay... let's walk together.",
            "sudden tenderness and happy little laugh, gentle",
        ),),
    ),
    VoiceLine(
        "VL-037", "boy",
        "Lit windows at night",
        "Her pencerede bir masa, her masada birileri. Benim masam çok uzakta.",
        (s(
            "A table in every window, someone at every table... <short pause> My table is very far away.",
            "slow and quiet, aching",
        ),),
    ),
    VoiceLine(
        "VL-038", "boy",
        "A familiar-looking street (Parallel Earth)",
        "Bu sokağı biliyorum. Ama sokak beni bilmiyor.",
        (s(
            "I know this street... but the street doesn't know me.",
            "puzzled then sad, quiet",
        ),),
    ),
    VoiceLine(
        "VL-039", "boy",
        "A market with shouting vendors",
        "Hiçbir kelimeyi anlamıyorum ama hepsi aynı şeyi söylüyor gibi: yaşıyoruz.",
        (s(
            "I don't understand a single word... but they all seem to say the same thing: we're alive.",
            "warm and amazed, slow, smiling on the last word",
        ),),
    ),
    VoiceLine(
        "VL-040", "boy",
        "An old man feeding pigeons",
        "Güvercinler beni fark ediyor. Demek ki hâlâ buradayım.",
        (s(
            "The pigeons notice me... so I'm still here.",
            "soft, small relieved smile",
        ),),
    ),

    # Nature, landscapes, quiet worlds (VL-041 .. VL-050)
    VoiceLine(
        "VL-041", "boy",
        "A forest unlike any before",
        "Bu ağaçlar başka bir şarkı söylüyor.",
        (s(
            "These trees are singing a different song.",
            "hushed, amazed, slow",
        ),),
    ),
    VoiceLine(
        "VL-042", "boy",
        "Standing on a cliff over the sea",
        "Burası o kadar büyük ki, kaybolmak bile küçük kalıyor.",
        (s(
            "<breath> This place is so big... even being lost feels small here.",
            "calm with awe, slow",
        ),),
    ),
    VoiceLine(
        "VL-043", "boy",
        "Snow falling in silence",
        "Kar her şeyi susturuyor. Kafamın içindekiler hariç.",
        (s(
            "Snow makes everything quiet... except what's inside my head.",
            "quiet, almost a whisper, hint of a sad smile",
        ),),
    ),
    VoiceLine(
        "VL-044", "boy",
        "A desert at dawn",
        "Güneş buraya da doğuyor. Kimse beklemese bile.",
        (s(
            "The sun rises here too... even if nobody's waiting for it.",
            "calm, gentle hope rising",
        ),),
    ),
    VoiceLine(
        "VL-045", "boy",
        "A river",
        "Nehir nereye gittiğini biliyor. Ben bilmiyorum, ama peşinden gidebilirim.",
        (s(
            "The river knows where it's going... I don't, but I can follow it.",
            "slow and thoughtful, small decision forming in the voice",
        ),),
    ),
    VoiceLine(
        "VL-046", "boy",
        "Lying in grass looking at the sky",
        "Bulutlar hiç acele etmiyor. Belki ben de etmemeliyim.",
        (s(
            "The clouds are never in a hurry... Maybe I shouldn't be either.",
            "relaxed, peaceful, almost sleepy",
        ),),
    ),
    VoiceLine(
        "VL-047", "boy",
        "Fireflies at night",
        "Küçük ışıklar... Sanki biri bana yol gösteriyor.",
        (s(
            "Little lights... like someone's showing me the way.",
            "whispered with wonder, childlike",
        ),),
    ),
    VoiceLine(
        "VL-048", "boy",
        "A storm approaching",
        "Fırtına geliyor. Korkmuyorum. Sadece biraz... tamam, korkuyorum.",
        (s(
            "A storm is coming. I'm not scared... just a little... <chuckle> okay, I'm scared.",
            "trying to sound brave, then breaking into an honest nervous laugh",
        ),),
    ),
    VoiceLine(
        "VL-049", "boy",
        "A waterfall",
        "Bu kadar gürültü varken düşünmek zorunda kalmamak ne güzel.",
        (s(
            "With all this noise... it's nice not to have to think. <sigh>",
            "relieved, raising voice slightly over noise, then a happy sigh",
        ),),
    ),
    VoiceLine(
        "VL-050", "boy",
        "An unbelievably beautiful view",
        "Keşke bunu birine gösterebilseydim. Herhangi birine.",
        (s(
            "I wish I could show this to someone... anyone.",
            "soft, beauty and loneliness together, slight crack on anyone",
        ),),
    ),

    # Space and huge scales (VL-051 .. VL-056)
    VoiceLine(
        "VL-051", "boy",
        "First time in space",
        "Yıldızlar bu kadar çok muydu? Hiç saymamıştım.",
        (s(
            "Were there always this many stars? I never counted.",
            "breathless whisper of wonder, slow",
        ),),
    ),
    VoiceLine(
        "VL-052", "boy",
        "Seeing a planet from orbit",
        "Koca bir dünya. Ve ben onun üstünde bir yerde kaybolabilirim.",
        (s(
            "A whole world... and I could get lost somewhere on it.",
            "quiet, overwhelmed, slow",
        ),),
    ),
    VoiceLine(
        "VL-053", "boy",
        "Near the black hole",
        "Işığın bile kaçamadığı yer. Ben de kaçamadım, bir şey anlıyorum ondan.",
        (s(
            "A place where even light can't escape... I couldn't either. I kind of get it.",
            "low and calm, strange kinship, tiny bitter smile",
        ),),
    ),
    VoiceLine(
        "VL-054", "boy",
        "Zooming down to a tiny scale",
        "Bir toz tanesinde bile bir evren var. Benim için yer var mı acaba?",
        (s(
            "Even a speck of dust has a universe in it... Is there room for me somewhere?",
            "amazed then quietly hopeful",
        ),),
    ),
    VoiceLine(
        "VL-055", "boy",
        "Floating in silence",
        "Burada ses yok. Kalbimi duyabiliyorum. Hâlâ atıyor.",
        (s(
            "There's no sound here... <short pause> I can hear my heart... <short pause> It's still beating.",
            "whispered, very slow, ending with gentle relief",
        ),),
    ),
    VoiceLine(
        "VL-056", "boy",
        "Looking at a galaxy",
        "Bir yerde, bunların birinde, masa hâlâ kurulu.",
        (s(
            "Somewhere, in one of these... the table is still set.",
            "very soft, aching hope, slow",
        ),),
    ),

    # Anomalies and strange worlds (VL-057 .. VL-064)
    VoiceLine(
        "VL-057", "boy",
        "Gravity flips",
        "Tamam. Yukarı artık aşağı. Neden olmasın.",
        (s(
            "Okay. Up is down now. Why not.",
            "deadpan, unimpressed, dry comic timing",
        ),),
    ),
    VoiceLine(
        "VL-058", "boy",
        "His shadow moves on its own",
        "Gölgem benden önce gitti. En azından biri yolu biliyor.",
        (s(
            "My shadow went ahead without me... At least one of us knows the way.",
            "uneasy then wryly amused",
        ),),
    ),
    VoiceLine(
        "VL-059", "boy",
        "Everything turns into 2D",
        "Düzleştim. Bu sefer gerçekten.",
        (s(
            "I'm flat... and this time I mean it literally.",
            "surprised, then a dry joke",
        ),),
    ),
    VoiceLine(
        "VL-060", "boy",
        "Same room repeating forever",
        "Bu odadan çıktım. Yine bu odadayım. Yine çıktım. Yine...",
        (s(
            "I left this room. I'm in this room again. I left again. Again... <sigh>",
            "getting faster and more nervous, then stopping with a tired sigh",
        ),),
    ),
    VoiceLine(
        "VL-061", "boy",
        "Raining upwards",
        "Yağmur geri dönmeye karar vermiş. Keşke ben de karar verebilsem.",
        (s(
            "The rain decided to go back up... I wish I could decide that too.",
            "soft, half amazed, half sad",
        ),),
    ),
    VoiceLine(
        "VL-062", "boy",
        "A door opening onto the same world",
        "Kapı bile beni bir yere götürmek istemiyor.",
        (s(
            "Even the door doesn't want to take me anywhere. <sigh>",
            "tired, comic self-pity, small sigh",
        ),),
    ),
    VoiceLine(
        "VL-063", "boy",
        "Objects from other worlds appearing",
        "Başka evrenlerden eşyalar geliyor. Ben de bir eşya mıyım onlar için?",
        (s(
            "Things are coming from other universes... Am I just a thing to them?",
            "curious then quietly unsettled",
        ),),
    ),
    VoiceLine(
        "VL-064", "boy",
        "A world in a painted style",
        "Her şey boyanmış gibi. Ben bile.",
        (s(
            "Everything looks painted... even me.",
            "soft wonder, looking at his own hands",
        ),),
    ),

    # Belonging, hope, keeping going (VL-065 .. VL-076)
    VoiceLine(
        "VL-065", "boy",
        "After many worlds",
        "Artık kaç dünya geçtiğimi saymıyorum. Sayılar da kayboldu.",
        (s(
            "I stopped counting the worlds... The numbers got lost too.",
            "calm and tired, gentle irony",
        ),),
    ),
    VoiceLine(
        "VL-066", "boy",
        "Waking up after resting",
        "Uyudum. Rüyamda hiç kaybolmadım.",
        (s(
            "I slept... In my dream, I was never lost.",
            "sleepy and soft, sad little smile",
        ),),
    ),
    VoiceLine(
        "VL-067", "boy",
        "Choosing a portal",
        "Hangisi doğru kapı bilmiyorum. Ama durmak hiçbirini açmıyor.",
        (s(
            "I don't know which door is the right one... <breath> but standing still doesn't open any of them.",
            "quietly determined",
        ),),
    ),
    VoiceLine(
        "VL-068", "boy",
        "A warm café world",
        "Burası sıcak. İnsanlar gülüyor. Belki biraz kalırım.",
        (s(
            "It's warm here. People are laughing... Maybe I'll stay a little.",
            "relaxed and warm, almost content",
        ),),
    ),
    VoiceLine(
        "VL-069", "boy",
        "Talking to himself to stay brave",
        "Sakin ol. Sen hep bir yolunu bulursun. Değil mi? Değil mi?",
        (s(
            "Calm down. You always find a way... Right? <short pause> ...Right?",
            "self-encouragement, steady at first, then repeated question smaller and more fragile",
        ),),
    ),
    VoiceLine(
        "VL-070", "boy",
        "Realising every world is unique",
        "Hiçbir dünya ikinci kez gelmiyor. Belki ben de öyleyim.",
        (s(
            "No world ever comes twice... Maybe I'm like that too.",
            "slow, realisation turning into quiet comfort",
        ),),
    ),
    VoiceLine(
        "VL-071", "boy",
        "Seeing his reflection",
        "Aynadaki çocuk hâlâ ben miyim? Biraz yorgun görünüyor.",
        (s(
            "Is the boy in the mirror still me? He looks a little tired.",
            "quiet, studying himself, tired half-smile",
        ),),
    ),
    VoiceLine(
        "VL-072", "boy",
        "Hearing a faint voice like his mother's (EV-072 The Call, very rare)",
        "Anne? ...Yok. Rüzgârmış.",
        (s(
            "<breath> Mom? <long pause> ...No. Just the wind.",
            "sudden hopeful breath on Mom, then quiet and crushed but trying to stay calm",
        ),),
    ),
    VoiceLine(
        "VL-073", "boy",
        "Smiling for the first time in a long while",
        "Güldüm. Ne zamandır gülmüyordum. Kimse görmedi ama oldu işte.",
        (s(
            "<chuckle> I laughed... I haven't laughed in so long. Nobody saw it, but it happened.",
            "surprised at himself, light and warm, small real laugh at the start",
        ),),
    ),
    VoiceLine(
        "VL-074", "boy",
        "Before a big jump",
        "Ya düşersem? ...Ya uçarsam?",
        (
            s("What if I fall?", "nervous, hesitating"),
            s("<short pause> <breath> ...What if I fly?", "sudden courage, breath of excitement"),
        ),
    ),
    VoiceLine(
        "VL-075", "boy",
        "Thinking about all the worlds",
        "Belki kaybolmadım. Belki her yer biraz benim.",
        (s(
            "Maybe I'm not lost... Maybe every place is a little bit mine.",
            "slow and peaceful, warm, like a quiet discovery",
        ),),
    ),
    VoiceLine(
        "VL-076", "boy",
        "Late in the journey, walking on",
        "Yürümeye devam. Masa beklesin. Ben bir gün gelirim.",
        (s(
            "Keep walking... Let the table wait. I'll get there one day.",
            "calm, tired but hopeful, last sentence almost a promise",
        ),),
    ),
)

LINE_MAP = {line.id: line for line in LINES}


def load_api_key() -> str:
    """Load GEMINI_API_KEY from environment or workspace .env without logging it."""
    env_key = os.environ.get("GEMINI_API_KEY", "").strip().strip('"').strip("'")
    if env_key:
        return env_key
    env_file = ROOT / ".env"
    if env_file.is_file():
        for raw_line in env_file.read_text(encoding="utf-8").splitlines():
            line = raw_line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            k, v = line.split("=", 1)
            if k.strip() == "GEMINI_API_KEY":
                val = v.strip().strip('"').strip("'")
                if val:
                    return val
    raise RuntimeError("GEMINI_API_KEY not found in environment or .env")


def inspect_wav(path: pathlib.Path) -> dict[str, float | int]:
    """Validate RIFF WAV PCM and return audio metrics."""
    with wave.open(str(path), "rb") as wf:
        channels = wf.getnchannels()
        sampwidth = wf.getsampwidth()
        rate = wf.getframerate()
        nframes = wf.getnframes()
        raw = wf.readframes(nframes)
    if sampwidth != 2:
        raise RuntimeError(f"Expected 16-bit PCM WAV, got sampwidth={sampwidth} in {path}")
    samples = np.frombuffer(raw, dtype=np.int16).astype(np.float32) / 32768.0
    dur = nframes / max(1, rate)
    peak = float(np.max(np.abs(samples))) if len(samples) else 0.0
    rms = float(np.sqrt(np.mean(samples * samples))) if len(samples) else 0.0
    peak_db = 20.0 * np.log10(max(peak, 1e-7))
    rms_db = 20.0 * np.log10(max(rms, 1e-7))
    if dur < 0.8:
        raise RuntimeError(f"WAV duration too short ({dur:.2f}s): {path}")
    if rms_db < -50.0:
        raise RuntimeError(f"WAV appears silent (RMS={rms_db:.1f} dBFS): {path}")
    if peak_db > -0.05:
        raise RuntimeError(f"WAV appears clipped (peak={peak_db:.2f} dBFS): {path}")
    return {
        "sample_rate": rate,
        "channels": channels,
        "bits": sampwidth * 8,
        "duration_s": dur,
        "rms_dbfs": rms_db,
        "peak_dbfs": peak_db,
    }


INTERACTIONS_URL = "https://generativelanguage.googleapis.com/v1beta/interactions"


class DailyQuotaExceededError(RuntimeError):
    """Raised immediately when the model's daily request quota is exhausted."""


class HttpStatusError(RuntimeError):
    """HTTP error carrying status code for retry classification."""

    def __init__(self, status: int, message: str) -> None:
        super().__init__(f"HTTP {status}: {message}")
        self.status = status
        self.message = message


def _call_tts_segments(api_key: str, model: str, voice_id: str, segments: Sequence[Segment]) -> bytes:
    """Invoke Gemini 3.8 TTS via direct REST Interactions API and return raw WAV bytes."""
    content = [
        {
            "type": "text",
            "text": seg.text,
            "annotations": [{"type": "speech_metadata", "style": seg.style}],
        }
        for seg in segments
    ]
    payload = json.dumps({
        "model": model,
        "input": [{"type": "user_input", "content": content}],
        "response_format": {"type": "audio"},
        "generation_config": {"speech_config": [{"voice": voice_id}]},
    }).encode("utf-8")

    req = urllib.request.Request(
        INTERACTIONS_URL,
        data=payload,
        headers={"x-goog-api-key": api_key, "Content-Type": "application/json"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            body = json.loads(resp.read().decode("utf-8"))
    except urllib.error.HTTPError as exc:
        err_text = exc.read().decode("utf-8", "replace")
        if exc.code == 429 and ("per day" in err_text.lower() or "daily" in err_text.lower()):
            raise DailyQuotaExceededError(err_text) from exc
        raise HttpStatusError(exc.code, err_text) from exc

    audio_b64: str | None = None
    audio_mime: str | None = None
    for step in body.get("steps", []) or []:
        if step.get("type") != "model_output":
            continue
        for item in step.get("content", []) or []:
            if item.get("type") == "audio" and item.get("data"):
                audio_b64 = item["data"]
                audio_mime = item.get("mime_type")

    if not audio_b64:
        raise RuntimeError(f"No output audio returned (status={body.get('status')})")
    raw = base64.b64decode(audio_b64)
    if not raw.startswith(b"RIFF"):
        raise RuntimeError(f"Unexpected non-RIFF audio payload (mime={audio_mime})")
    return raw


def synthesize_line(
    api_key: str,
    model: str,
    voice_id: str,
    segments: Sequence[Segment],
    out_path: pathlib.Path,
) -> dict[str, float | int]:
    """Generate a single WAV file with fail-fast daily-429 handling, retries, and WAV QC."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    last_err: Exception | None = None
    active_segments = list(segments)

    for attempt in range(1, 5):
        try:
            wav_bytes = _call_tts_segments(api_key, model, voice_id, active_segments)
            tmp_path = out_path.with_suffix(".wav.tmp")
            tmp_path.write_bytes(wav_bytes)
            metrics = inspect_wav(tmp_path)
            tmp_path.replace(out_path)
            return metrics
        except DailyQuotaExceededError:
            raise
        except Exception as exc:
            last_err = exc
            # If multi-segment single-speaker content fails with 400, combine into 1 segment and retry.
            if (
                isinstance(exc, HttpStatusError)
                and exc.status == 400
                and len(active_segments) > 1
                and attempt == 1
            ):
                combined_text = " ".join(seg.text for seg in active_segments)
                combined_style = "; then ".join(seg.style for seg in active_segments)
                active_segments = [Segment(text=combined_text, style=combined_style)]
            if attempt < 4:
                if isinstance(exc, HttpStatusError) and exc.status == 429:
                    time.sleep(5.0 * attempt)
                else:
                    time.sleep(2.0 * attempt)

    raise RuntimeError(f"Failed to synthesize {out_path.name} after 4 attempts: {last_err}")


def load_registry() -> dict:
    if REGISTRY_PATH.is_file():
        return json.loads(REGISTRY_PATH.read_text(encoding="utf-8"))
    return {}


def save_registry(data: dict) -> None:
    REGISTRY_PATH.parent.mkdir(parents=True, exist_ok=True)
    REGISTRY_PATH.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def get_or_create_boy_custom_voice(client: genai.Client) -> str:
    """Reuse or create the persistent Voice Design teen boy voice."""
    reg = load_registry()
    existing = reg.get("boy_custom_voice")
    if isinstance(existing, dict) and existing.get("id"):
        try:
            v = client.voices.get(id=existing["id"])
            if getattr(v, "id", None):
                return v.id
        except Exception:
            pass

    created = client.voices.create(store=True, voice=BOY_CUSTOM_VOICE_SPEC)
    reg["boy_custom_voice"] = {
        "id": created.id,
        "display_name": BOY_CUSTOM_VOICE_SPEC["display_name"],
        "gender": BOY_CUSTOM_VOICE_SPEC["gender"],
        "language_code": BOY_CUSTOM_VOICE_SPEC["language_code"],
        "prompt": BOY_CUSTOM_VOICE_SPEC["prompted"]["input"],
        "model": MODEL_ID,
    }
    save_registry(reg)
    return created.id


def resolve_voice_alias(name: str) -> str:
    """Resolve 'BoyCustom' alias via voices_registry.json, else pass voice ID/name through."""
    if name.lower() in {"boycustom", "boy_custom", "custom"}:
        reg = load_registry()
        vid = reg.get("boy_custom_voice", {}).get("id")
        if not vid:
            raise RuntimeError("BoyCustom voice not found in voices_registry.json; run --audition first.")
        return vid
    return name


def run_audition(client: genai.Client, api_key: str, model: str) -> int:
    DEFAULT_AUDITION_DIR.mkdir(parents=True, exist_ok=True)
    vl001 = LINE_MAP["VL-001"]
    vl002 = LINE_MAP["VL-002"]

    boy_custom_id: str | None = None
    boy_custom_note = ""
    try:
        boy_custom_id = get_or_create_boy_custom_voice(client)
        print(f"BoyCustom Voice Design ID: {boy_custom_id}")
        boy_custom_note = (
            f"BoyCustom Voice ID: {boy_custom_id}\n"
            f"BoyCustom Prompt: {BOY_CUSTOM_VOICE_SPEC['prompted']['input']}"
        )
        third_boy = ("VL-001_BoyCustom.wav", vl001, boy_custom_id, f"BoyCustom ({boy_custom_id})")
    except Exception as exc:
        print(f"[WARN] Voice Design unavailable ({exc}); falling back to prebuilt male voice Achird.")
        boy_custom_note = f"BoyCustom fallback: Achird (Voice Design error: {exc})"
        third_boy = ("VL-001_Achird.wav", vl001, "Achird", "Achird (prebuilt male, friendly/warm fallback)")

    auditions = [
        third_boy,
        ("VL-001_Enceladus.wav", vl001, "Enceladus", "Enceladus (prebuilt male, breathy/intimate)"),
        ("VL-001_Puck.wav", vl001, "Puck", "Puck (prebuilt male, youthful/natural)"),
        ("VL-002_Sulafat.wav", vl002, "Sulafat", "Sulafat (prebuilt female, warm)"),
        ("VL-002_Vindemiatrix.wav", vl002, "Vindemiatrix", "Vindemiatrix (prebuilt female, gentle)"),
        ("VL-002_Achernar.wav", vl002, "Achernar", "Achernar (prebuilt female, soft)"),
    ]

    notes_lines = [
        "# UNFOUND Phase 1 Voice Auditions",
        f"Model: {model}",
        boy_custom_note,
        "",
    ]

    for filename, line, voice_id, desc in auditions:
        out_path = DEFAULT_AUDITION_DIR / filename
        m = synthesize_line(api_key, model, voice_id, line.segments, out_path)
        print(
            f"[OK] {filename}: {m['duration_s']:.2f}s | {m['sample_rate']}Hz {m['channels']}ch "
            f"| RMS={m['rms_dbfs']:.1f}dBFS | Peak={m['peak_dbfs']:.1f}dBFS"
        )
        notes_lines.extend([
            f"## {filename}",
            f"- Line ID: {line.id} ({line.context})",
            f"- Voice: {desc}",
            f"- Style: {line.segments[0].style}",
            f"- Spoken Text: {line.segments[0].text}",
            (
                f"- Metrics: {m['duration_s']:.2f}s, {m['sample_rate']}Hz, {m['channels']}ch, "
                f"{m['bits']}-bit, RMS={m['rms_dbfs']:.1f} dBFS, Peak={m['peak_dbfs']:.1f} dBFS"
            ),
            "",
        ])
        time.sleep(0.3)

    (DEFAULT_AUDITION_DIR / "audition_notes.txt").write_text("\n".join(notes_lines), encoding="utf-8")
    print(f"Audition complete -> {DEFAULT_AUDITION_DIR}")
    return 0


def run_generate(
    api_key: str,
    model: str,
    boy_voice_arg: str,
    mother_voice_arg: str,
    out_dir: pathlib.Path,
    skip_existing: bool,
    only_ids: set[str] | None,
    workers: int = 2,
) -> int:
    out_dir.mkdir(parents=True, exist_ok=True)
    boy_voice = resolve_voice_alias(boy_voice_arg)
    mother_voice = resolve_voice_alias(mother_voice_arg)

    targets = [l for l in LINES if not only_ids or l.id in only_ids]
    if not targets:
        raise RuntimeError("No matching line IDs selected.")

    print_lock = threading.Lock()
    stop_event = threading.Event()
    results: dict[str, dict[str, float | int]] = {}
    model_used: dict[str, str] = {}
    errors: dict[str, Exception] = {}
    daily_quota_error: list[str] = []

    def process_one(idx: int, line: VoiceLine) -> None:
        voice_id = mother_voice if line.speaker == "mother" else boy_voice
        out_path = out_dir / f"{line.id}.wav"
        try:
            if skip_existing and out_path.is_file():
                m = inspect_wav(out_path)
                results[line.id] = m
                model_used[line.id] = "existing"
                with print_lock:
                    print(
                        f"[{idx:02d}/{len(targets):02d} SKIP] {out_path.name}: "
                        f"{m['duration_s']:.2f}s | RMS={m['rms_dbfs']:.1f}dBFS | Peak={m['peak_dbfs']:.1f}dBFS",
                        flush=True,
                    )
                return

            if stop_event.is_set():
                return

            m = synthesize_line(api_key, model, voice_id, line.segments, out_path)
            results[line.id] = m
            model_used[line.id] = model
            with print_lock:
                print(
                    f"[{idx:02d}/{len(targets):02d} OK] {out_path.name}: "
                    f"{m['duration_s']:.2f}s | RMS={m['rms_dbfs']:.1f}dBFS | Peak={m['peak_dbfs']:.1f}dBFS",
                    flush=True,
                )
        except DailyQuotaExceededError as exc:
            first_hit = not stop_event.is_set()
            stop_event.set()
            if first_hit:
                daily_quota_error.append(str(exc))
                with print_lock:
                    print(f"[{idx:02d}/{len(targets):02d} QUOTA] {out_path.name}: {exc}", file=sys.stderr, flush=True)
        except Exception as exc:
            errors[line.id] = exc
            with print_lock:
                print(f"[{idx:02d}/{len(targets):02d} ERR] {out_path.name}: {exc}", file=sys.stderr, flush=True)

    max_workers = max(1, min(workers, len(targets)))
    if max_workers == 1:
        for idx, line in enumerate(targets, 1):
            process_one(idx, line)
            if not stop_event.is_set():
                time.sleep(0.2)
    else:
        with concurrent.futures.ThreadPoolExecutor(max_workers=max_workers) as pool:
            futs = [pool.submit(process_one, idx, line) for idx, line in enumerate(targets, 1)]
            concurrent.futures.wait(futs)

    voices_txt = [
        "# UNFOUND Voice Lines — Google AI Studio / Gemini 3.8 TTS",
        f"Run model: {model}",
        f"Boy voice: {boy_voice_arg} ({boy_voice})",
        f"Mother voice: {mother_voice_arg} ({mother_voice})",
        "",
    ]

    for line in LINES:
        out_path = out_dir / f"{line.id}.wav"
        m = results.get(line.id)
        if m is None and out_path.is_file():
            try:
                m = inspect_wav(out_path)
                model_used.setdefault(line.id, "existing")
            except Exception:
                m = None
        if m is None:
            continue
        voice_id = mother_voice if line.speaker == "mother" else boy_voice
        style_summary = " || ".join(seg.style for seg in line.segments)
        text_summary = " ".join(seg.text for seg in line.segments)
        voices_txt.extend([
            (
                f"{out_path.name} | speaker={line.speaker} | voice={voice_id} | "
                f"model={model_used.get(line.id, model)} | dur={m['duration_s']:.2f}s | "
                f"rms={m['rms_dbfs']:.1f}dBFS | peak={m['peak_dbfs']:.1f}dBFS"
            ),
            f"  context: {line.context}",
            f"  tr: {line.tr}",
            f"  style: {style_summary}",
            f"  text: {text_summary}",
            "",
        ])

    (out_dir / "voices.txt").write_text("\n".join(voices_txt), encoding="utf-8")
    if daily_quota_error:
        print(f"Stopped early due to daily quota limit ({len(results)}/{len(targets)} ready).", file=sys.stderr)
        return 2
    if errors:
        print(f"Completed with {len(errors)} error(s): {', '.join(sorted(errors))}", file=sys.stderr)
        return 1
    print(f"Generated/verified {len(results)} files -> {out_dir}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate UNFOUND voice lines via Gemini 3.8 TTS")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--audition", action="store_true", help="Generate Phase 1 audition clips (3 Boy + 3 Mother)")
    mode.add_argument("--generate", action="store_true", help="Generate full UNFOUND line set")
    parser.add_argument("--model", default=MODEL_ID, help="TTS model ID (e.g. gemini-3.8-flash-tts or gemini-3.8-flash-lite-tts)")
    parser.add_argument("--boy-voice", default="BoyCustom", help="Boy voice ID/name or BoyCustom")
    parser.add_argument("--mother-voice", default="Sulafat", help="Mother voice ID/name")
    parser.add_argument("--out", type=pathlib.Path, default=DEFAULT_OUT_DIR)
    parser.add_argument("--skip-existing", action="store_true")
    parser.add_argument("--only", help="Comma-separated line IDs (e.g. VL-001,VL-005)")
    parser.add_argument("--workers", type=int, default=2, help="Concurrent TTS workers for --generate")
    args = parser.parse_args()

    api_key = load_api_key()

    if args.audition:
        client = genai.Client(api_key=api_key, http_options={"api_version": "v1beta"})
        return run_audition(client, api_key, args.model)

    only_ids = {x.strip() for x in args.only.split(",") if x.strip()} if args.only else None
    return run_generate(
        api_key,
        args.model,
        args.boy_voice,
        args.mother_voice,
        args.out,
        args.skip_existing,
        only_ids,
        workers=args.workers,
    )


if __name__ == "__main__":
    raise SystemExit(main())
