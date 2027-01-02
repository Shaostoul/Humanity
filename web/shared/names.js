/* ── names.js ────────────────────────────────────────────────────────────────
 * What a person's name on a server may be made of, in any alphabet, and when two
 * names are the same (2026-12-22, docs/design/names.md). The website's twin of
 * crates/humanity-protocol/src/names.rs, where each rule's reason is written; both
 * are held to scripts/tests/fixtures/names-v1.json. The server has the last word:
 * it alone knows who holds a name, or one that looks like it.
 *
 *   HosNames.tidy(typed)            a typed name as it would be kept
 *   HosNames.check(name)            '' when good, else 'form', 'mixed' or 'reserved'
 *   HosNames.reserved(name)         the app's or the server's own name, or its lookalike
 *   HosNames.folded(name)           one spelling of its capitals
 *   HosNames.same(a, b)             the same name, in any capitals
 *   HosNames.mentions(text, known)  [{start, end, name}] the @names somebody goes by;
 *                                   known(foldedName) says whether somebody does
 *
 * A classic script in the browser and a CommonJS module under Node.
 * ─────────────────────────────────────────────────────────────────────────── */
(function (root) {
  'use strict';

  const LETTERS_MAX = 24;
  const BYTES_MAX = 160;
  const MENTIONS_MAX = 50;

  /** Nobody's names: names.rs RESERVED, held equal by the test. */
  const RESERVED = [
    'System', 'HumanityOS', 'HumanityOSApp', 'Humanity', 'UnitedHumanity', 'FromThisServer', 'ThisServer', 'Server', 'App',
    'Sistema', 'Servidor', 'EsteServidor', 'DeEsteServidor', 'Système', 'Serveur', 'システム', 'サーバー', '系统', '服务器', '这个服务器', '来自这个服务器', '应用',
    '系統', '伺服器', '服務器', '這個服務器', '來自這個服務器', '應用',
  ];

  // The letters that can imitate a reserved name, by what they look like. Written by a test of
  // names.rs (names_tests.rs, the_websites_lookalikes_are_these) out of Unicode's table of
  // confusable characters, through the unicode-security crate. Copyright (c) 1991-2026 Unicode, Inc.,
  // under the Unicode License v3 (https://www.unicode.org/license.txt).
  const LOOKALIKES = {"a":"ɑΆΑάαАаӐӑӒӓᎪᏎᗅἀἁἂἃἄἅἆἇἈἉἊἋἌἍἎἏὰᾀᾁᾂᾃᾄᾅᾆᾇᾈᾉᾊᾋᾌᾍᾎᾏᾰᾱᾲᾳᾴᾶᾷᾸᾹᾺᾼꓮꭤꮞ𐊠𑢯𖽀","aa":"Ꜳꜳ","ae":"ÆæǢǣǼǽӔӕ","ao":"Ꜵꜵ","au":"Ꜷꜷ","av":"ꜸꜹꜺꜻ","ay":"Ꜽꜽ","d":"ÐĐđƉƋƌɖɗԁᎠᏧᑯᗞᗪꓒꓓ","e":"ƷǮȜɆɇΈΕЀЁЕЗеѐёҘҽҿӖӗӞӠՅ३૩ᎬᜂᲕἘἙἚἛἜἝῈⲜⳄⳌⴹꓰꗋꝪꞫꣶꬲ𐊆𑢦𑢮𑣊𖼻","f":"ƑƒʄϜքߓᖴᵮẝꓝꞘꞙꬵ𐊇𐊥𐔥𑢢𑣂","fn":"ʩ","h":"ĦħɦΉΗНћҢҺһӇӉհႹᎻᏂᏲᕼἨἩἪἫἬἭἮἯᾘᾙᾚᾛᾜᾝᾞᾟῊῌⱧⲎꓧꚕ𐋏","l":"ÌÍÎÏìíîïĨĩĪīĬĭĮįİıŁłƖƗƚǀǏǐȈȉȊȋɨɩɪɫɭΊΐΙΪίιϊІЇіїӀӏւוןآأإا١ٳ۱ߊᎥᏞᒪᛁᛅᛐᵻᵼḬḭḮḯỈỉỊịἰἱἲἳἴἵἶἷἸἹἺἻἼἽἾἿὶῐῑῒῖῗῘῙῚⲒⲓⳐⵊⵏꓡꓲꕯꙇꞁꞮꟾꭵ𐊊𐌉𐐛𐔎𐔦𐤦𐰾𐲥𑢣𑢲𑣃𖫤𖵣𖼖𖼨𞅁","ll":"ǁװỺ","lll":"ꔖ","lo":"Ю","ls":"ʪ","m":"ΜϺМӍᎷᗰᛖⲘꓟ𐊰𐌑𐰡","n":"ŋƝƞɲɳΝήηղոռᵰἠἡἢἣἤἥἦἧὴᾐᾑᾒᾓᾔᾕᾖᾗῂῃῄῆῇⲚꓠ𐔓𑪾","o":"ØøƟǾǿɵΌΘΟθοσόϭОоѲѳӦӧӨөӪӫՕօסةه٥ھۀہۂۃە۵ۿ߀ߋࡀ०০੦૦ଠ୦௦౦೦ഠ൦๐໐တဝ၀თჿᄋᆼዐፀᎤᎾᏫ០ᨲᩅ᪀᪐ᲂᲿᴏᴑὀὁὂὃὄὅὈὉὊὋὌὍὸῸⲐⲑⲞⲟⴱⵁⵔ〇ꓳꚢꝊꝋꬽꬾꭴꮎꮻ𐊒𐊫𐌏𐐄𐐬𐓂𐓪𐔖𐔞𐤬𐰗𐴇𑄖𑄤𑓐𑢵𑣈𑣗𑣠𖦛𖫩𞅀𞋰","oe":"Œœ","oo":"ᅇᇮꚘꚙꝎꝏ","oy":"Ѹѹ","oー":"으","oーo":"응","p":"þƥƿΡρϸРрᏢᑭᵽῤῥῬⲢⲣⳎⳏꓑ𐊕","r":"ƦɌɍɼɽгѓғᎡᏒᖇᴦᵲⲅꓣꭇꭈꮁ𐒴𖨙𖼵","rn":"ɱՠᵯḿṁṃꭑ𑜀𑣣","s":"ƼƽʂЅѕՏടႽჽᏕᏚᲽᵴꓢꕶꜱꟅꮪ𐊖𐐠𐑈𑢻𑣁𖫖𖼺","t":"ŦŧƫƭƮȾΤТҬߠᎢᎿᜪᲄᵵⲦㄒ丅ꓔꔋꚌ𐊗𐊱𐌕𐓒𑢼𑣆𖼊","te":"Ꜩ","tf":"ꝷ","ts":"ʦ","u":"ɄʋΰυϋύџՍսሀᏌᑌᴜᵾὐὑὒὓὔὕὖὗὺῠῡῢῦῧꓴꞟꭎꭒꮜ𐓎𐓶𑢸𑣘𖽂","ue":"ᵫ","uo":"ꭣ","v":"νѴѵѶѷט٧۷Ꮩᐯᴠⴸꓦꛟꮩ𐔝𐰟𑜆𑢠𑣀𖼈𞅅","y":"ƴɎɏɣʏΎΥΫγЎУуўҮүҰұӮӯӰӱӲӳߌყᎩᎽᶌỿὙὛὝὟῨῩῪⲨⲩㄚ丫ꓬꚲꭚ𐊲𐰠𑢤𑣄𑣜𖽃","サﾞ":"ザ","シﾞ":"ジ","ス":"ꚧ","スﾞ":"ズ","テﾞ":"デ","ー":"ᅳᯇ一ꟷ","ーー":"ᆖ","八":"ハパ","八ﾞ":"バ","厶":"ム","器":"𠾖"};

  const LETTER = /^[\p{L}\p{Nl}]$/u;
  const MARK = /^[\p{Mn}\p{Mc}]$/u;
  const DIGIT = /^\p{Nd}$/u;
  // What nobody sees, and the strokes that only stretch a word (tatweel, N'Ko's).
  const UNSEEN = /[\p{Cf}\p{Default_Ignorable_Code_Point}\u0640\u07FA]/gu;

  const isLetter = (c) => LETTER.test(c);
  const isMark = (c) => MARK.test(c);
  const isDigit = (c) => DIGIT.test(c);
  const isWord = (c) => isLetter(c) || isMark(c) || isDigit(c);
  const isPart = (c) => c === '-' || c === '_' || (isWord(c) && c.replace(UNSEEN, '') === c);

  function settled(s) {
    return String(s).normalize('NFKC').split('\u0E4D\u0E32').join('\u0E33').split('\u0ECD\u0EB2').join('\u0EB3');
  }

  function tidy(typed) {
    const seen = settled(typed == null ? '' : typed).replace(UNSEEN, '');
    return settled(seen.split(/[\s\u0085]+/u).filter(Boolean).join('-'));
  }

  // Every script Unicode has. A browser that does not know the newest ones skips them.
  const SCRIPTS = ('Latn Hani Cyrl Arab Deva Beng Grek Hebr Thai Taml Telu Gujr Guru Knda Mlym Orya Sinh Mymr Khmr Laoo Tibt Ethi Armn Geor '
    + 'Adlm Aghb Ahom Armi Avst Bali Bamu Bass Batk Berf Bhks Brah Brai Bugi Buhd Cakm Cans Cari Cham Cher Chrs Copt Cpmn Cprt Diak Dogr Dsrt '
    + 'Dupl Egyp Elba Elym Gara Glag Gong Gonm Goth Gran Gukh Hano Hatr Hluw Hmng Hmnp Hung Ital Java Kali Kawi Khar Khoj Kits Krai Kthi Lana '
    + 'Lepc Limb Lina Linb Lisu Lyci Lydi Mahj Maka Mand Mani Marc Medf Mend Merc Mero Modi Mong Mroo Mtei Mult Nagm Nand Narb Nbat Newa Nkoo '
    + 'Nshu Ogam Olck Onao Orkh Osge Osma Ougr Palm Pauc Perm Phag Phli Phlp Phnx Plrd Prti Rjng Rohg Runr Samr Sarb Saur Sgnw Shaw Shrd Sidd '
    + 'Sidt Sind Sogd Sogo Sora Soyo Sund Sunu Sylo Syrc Tagb Takr Tale Talu Tang Tavt Tayo Tfng Tglg Thaa Tirh Tnsa Todr Tols Toto Tutg Ugar '
    + 'Vaii Vith Wara Wcho Xpeo Xsux Yezi Yiii Zanb').split(' ');
  // What one language uses together counts as one: Japanese, Korean, Chinese with Bopomofo.
  const TOGETHER = [['Hani', 'Hira', 'Kana'], ['Hani', 'Hang'], ['Hani', 'Bopo']];
  let alphabets = null;

  /** One pattern per alphabet, for a text written wholly in it and in what belongs to none. */
  function everyAlphabet() {
    if (!alphabets) {
      alphabets = [];
      for (const set of [...TOGETHER, ...SCRIPTS.map((s) => [s])]) {
        const letters = set.map((s) => '\\p{Script_Extensions=' + s + '}').join('');
        try { alphabets.push(new RegExp('^[' + letters + '\\p{Script_Extensions=Zyyy}\\p{Script_Extensions=Zinh}]*$', 'u')); } catch (e) { /* newer than this browser */ }
      }
    }
    return alphabets;
  }

  /** The zero of the number system digit `c` belongs to. */
  function zeroOf(c) {
    const n = c.codePointAt(0);
    let first = n;
    while (first > 0 && isDigit(String.fromCodePoint(first - 1))) first--;
    return n - ((n - first) % 10);
  }

  function marksInReason(chars) {
    if (isMark(chars[0]) || chars.some((c, i) => i > 0 && c === chars[i - 1] && isMark(c))) return false;
    return !/\p{Mn}{5}/u.test(chars.join(''));
  }

  function check(name) {
    if (typeof name !== 'string') return 'form';
    const chars = [...name];
    const letters = chars.filter((c) => !isMark(c)).length;
    if (letters < 1 || letters > LETTERS_MAX || new TextEncoder().encode(name).length > BYTES_MAX || !chars.every(isPart) || tidy(name) !== name || !marksInReason(chars)) return 'form';
    const zeros = new Set(chars.filter(isDigit).map(zeroOf));
    if (zeros.size > 1 || !everyAlphabet().some((a) => a.test(name))) return 'mixed';
    return reserved(name) ? 'reserved' : '';
  }

  const DIGIT_LOOKS = { 0: 'o', 1: 'l', i: 'l', 2: 'z', 3: 'e', 4: 'a', 5: 's', 6: 'g', 9: 'g', 7: 't', 8: 'b' };
  const LOOK_OF = new Map();
  for (const look of Object.keys(LOOKALIKES)) for (const c of LOOKALIKES[look]) LOOK_OF.set(c, look);

  /** A name as the reserved-name check compares it (names.rs reserved_key). */
  function reservedKey(name) {
    return [...String(name)].map((c) => LOOK_OF.get(c) || c).join('').normalize('NFD').replace(/[\p{M}_-]/gu, '').toLowerCase()
      .replace(/[0-9i]/g, (c) => DIGIT_LOOKS[c]).split('rn').join('m');
  }

  let reservedKeys = null;
  function reserved(name) {
    reservedKeys = reservedKeys || new Set(RESERVED.map(reservedKey));
    return reservedKeys.has(reservedKey(name)) || reservedKeys.has(reservedKey(folded(name)));
  }

  function folded(name) {
    if (/^[\x00-\x7f]*$/.test(name)) return String(name).toLowerCase();
    return settled(settled(name).toUpperCase().toLowerCase()).replace(/ς/g, 'σ').replace(/i\u0307/g, 'i');
  }

  const same = (a, b) => folded(a) === folded(b);

  const UNSPACED = /^[\p{Script_Extensions=Hani}\p{Script_Extensions=Hira}\p{Script_Extensions=Kana}\p{Script_Extensions=Bopo}\p{Script_Extensions=Thai}\p{Script_Extensions=Laoo}\p{Script_Extensions=Khmr}\p{Script_Extensions=Mymr}\p{Script_Extensions=Tibt}]$/u;

  function mentions(text, known) {
    const chars = [...String(text == null ? '' : text)];
    const at = [0];
    for (const c of chars) at.push(at[at.length - 1] + c.length);
    const found = [];
    for (let i = 0, read = 0; i < chars.length && read < MENTIONS_MAX;) {
      const address = i > 0 && isWord(chars[i - 1]) && !UNSPACED.test(chars[i - 1]);
      if (chars[i] !== '@' || address) { i++; continue; }
      read++;
      const start = i + 1;
      let run = start;
      while (run < chars.length && isPart(chars[run])) run++;
      let bare = run; // the run without the - and _ at its end
      while (bare > start && (chars[bare - 1] === '-' || chars[bare - 1] === '_')) bare--;
      const ends = [];
      for (let end = start + 1, letters = 0; end <= run; end++) {
        const c = chars[end - 1], next = chars[end];
        if (!isMark(c) && ++letters > LETTERS_MAX) break;
        if (end >= bare || (!isMark(next) && (UNSPACED.test(c) || UNSPACED.test(next)))) ends.push(end);
      }
      const end = ends.reverse().find((e) => known(folded(chars.slice(start, e).join(''))));
      if (end) found.push({ start: at[i], end: at[end], name: chars.slice(start, end).join('') });
      i = end || start;
    }
    return found;
  }

  /**
   * What the server says to somebody new who would go by `name`, before anything is kept: `refused`,
   * one of the words of names.refused or null, and `close_to`. Null when no answer came in four
   * seconds: the page goes on, and the sign-in says it. (GET /api/names/<name>, relay/handlers/names.rs.)
   */
  async function ask(name, fetcher) {
    try {
      const answer = await fetcher('/api/names/' + encodeURIComponent(name), { cache: 'no-store', signal: AbortSignal.timeout(4000) });
      const said = answer.ok ? await answer.json() : null;
      return said && typeof said === 'object' && 'refused' in said ? said : null;
    } catch (e) { return null; }
  }

  const api = { LETTERS_MAX, BYTES_MAX, RESERVED, tidy, check, reserved, folded, same, mentions, ask };
  root.HosNames = api;
  if (typeof module === 'object' && module && module.exports) module.exports = api;
})(typeof window !== 'undefined' ? window : globalThis);
