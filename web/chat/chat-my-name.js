// chat-my-name.js: who you are here (2026-12-21, GitHub #87 and #89; docs/design/
// accounts-on-a-server.md 2.7). The server holds the one name you go by and tells every page of
// yours (`my_name`) as it signs in and after a change; this keeps it, shows it where you look before
// you post (the message box and the Account button at the top), and says what came of asking for
// another. And what a typed command does: it goes to the server as itself, never as a message, so no
// line of it is drawn, and one that is not a command is stopped here (GitHub #91).
//
// Loaded right after app.js, whose myName, activeChannel and ws it shares.
'use strict';

/** The name typed at the sign-in screen just now, until the server says who this is. */
let nameEntered = null;
/** Whether a /nick was typed in this tab, whose answer is then shown here even when it is a no. */
let askedForName = false;
/** The account was brought to this browser with its 24 words just now (chat-ui.js), until the server says who it is. */
let accountBroughtBack = false;

/** The server says who I am here (`my_name`): kept and shown, and said when it is news. */
function takeMyName(msg) {
  const entered = nameEntered;
  nameEntered = null;
  if (msg.name) {
    myName = msg.name;
    try { localStorage.setItem('humanity_name', msg.name); } catch (e) { /* no storage: this page still knows it */ }
  }
  // Brought back here, and this server has no name for it: the welcome step asks for one.
  if (accountBroughtBack && !msg.name) {
    try {
      localStorage.removeItem('humanity_name');
      sessionStorage.setItem('hum_name_wanted', '1');
    } catch (e) { /* no storage: the page asks without saying why */ }
    location.replace('/start?welcome=1&return=/chat');
    return;
  }
  accountBroughtBack = false;
  showMyName();
  const asked = askedForName;
  if (msg.asked !== null && msg.asked !== undefined) askedForName = false;
  if (msg.refused) {
    // Asked for in Settings: the answer is there, so it is not repeated here.
    if (asked) sayRefused(msg.refused, msg.close_to);
  } else if (msg.was) {
    appLine('names.changed', { name: appArg.name(msg.name), was: appArg.name(msg.was) });
  } else if (msg.asked && asked) {
    appLine('names.same', { name: appArg.name(msg.name) });
  } else if (!msg.asked && msg.name && entered && !HosNames.same(entered, msg.name)) {
    appLine('names.known_as', { name: appArg.name(msg.name) });
  }
}

/** Why a name was refused, in the app's words (each key written out: app-line-key-web.test.js);
 *  `closeTo` is the name here an `alike` one is too close to. */
function sayRefused(why, closeTo) {
  switch (why) {
    case 'alike': appLine('names.refused.alike', { name: appArg.name(closeTo) }); break;
    case 'form': appLine('names.refused.form'); break;
    case 'held': appLine('names.refused.held'); break;
    case 'locked': appLine('names.refused.locked'); break;
    case 'mixed': appLine('names.refused.mixed'); break;
    case 'reserved': appLine('names.refused.reserved'); break;
    case 'taken': appLine('names.refused.taken'); break;
    case 'too_many': appLine('names.refused.too_many'); break;
    case 'too_often': appLine('names.refused.too_often'); break;
    default: appLine('names.refused.fault');
  }
}

/** My name on the Account button at the top, in its menu, and in the message box's hint. */
function showMyName() {
  const known = !!myName && identityConfirmed;
  const button = document.getElementById('account-name');
  if (button) button.textContent = known ? myName : '';
  const menu = document.getElementById('identity-name');
  if (menu) menu.textContent = known ? i18n.t('names.you_are', { name: myName }) : i18n.t('names.none');
  // Only over a room: a conversation's own hint names the person or the group it goes to.
  if (known && !activeDmPartner && !activeGroupId && !window.activeP2pGroup && !window.activeOrgChat && activeChannel) updateInputForChannel();
}

/**
 * A command typed in a room. Sent to the server as it is, which answers me alone, with no line of
 * mine drawn: it was never a message. One the server does not have is said here and not sent (while
 * the list has not loaded, the server says so instead). True when the line was a command.
 */
async function takeRoomCommand(content) {
  const cmd = HosChatCommands.typed(content);
  if (!cmd) return false;
  if (HosChatCommands.onTheServer(cmd) === false) {
    appLine('chat.commands.unknown');
    return true;
  }
  if (!ws || ws.readyState !== WebSocket.OPEN || !identityConfirmed) {
    appLine('held.not_connected');
    return true;
  }
  if (cmd === '/nick') askedForName = true;
  const timestamp = Date.now();
  const msg = { type: 'chat', from: myKey, from_name: myName, content, timestamp, channel: activeChannel };
  const pqSig = await pqSignChatMessage(content, timestamp);
  if (pqSig) msg.pq_signature = pqSig;
  ws.send(JSON.stringify(msg));
  if (window.hosOutbox) hosOutbox.lineWentNow(timestamp);
  return true;
}

/** A command typed to a person, a group or an organisation: stopped, since it would go to them as
 *  words. True when the line was one; the line stays in the box. */
function stopPrivateCommand(line) {
  if (!HosChatCommands.typed(line)) return false;
  appLine('chat.commands.not_here');
  return true;
}
