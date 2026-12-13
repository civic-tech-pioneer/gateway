// The gateway page (TECHNICAL 4): the routes as a table, a form to add or replace one, remove.
// It shows only its own texts for a failed call, never an error's words (F-PAGE-3).
const form = document.getElementById('add');
const hostInput = document.getElementById('host');
const headerInput = document.getElementById('header');
const valueInput = document.getElementById('value');
const alertBox = document.getElementById('error');
const body = document.querySelector('#routes tbody');
const none = document.getElementById('no-routes');

const SAY = {
  'bad-host': 'A host is a name such as api.example.com, or api.example.com:8443, without a scheme or path.',
  'bad-header': 'A header is a name such as Authorization or X-Api-Key; Host and Proxy- headers cannot be set.',
  'bad-value': 'A value names at least one vault key in braces, such as Bearer {jev.key}; keep the secret itself in the vault.',
  'not-page': 'Only the gateway page manages routes.',
};
const GENERIC = 'That did not work. Try again; if it goes on, restart watane.';

const say = (text) => { alertBox.textContent = text || ''; };

// A routes call: resolves with the ok value, or shows the refusal and rejects.
function call(fn, args) {
  return watane.call('routes.' + fn, args || null).then((result) => {
    if (result && Object.prototype.hasOwnProperty.call(result, 'err')) {
      say(Object.prototype.hasOwnProperty.call(SAY, result.err) ? SAY[result.err] : GENERIC);
      throw new Error('refused');
    }
    return result ? result.ok : result;
  }, () => { say(GENERIC); throw new Error('failed'); });
}

function cell(row, text, className) {
  const td = document.createElement('td');
  td.textContent = text;
  if (className) td.className = className;
  row.appendChild(td);
  return td;
}

function button(text, className, onClick) {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = className;
  b.textContent = text;
  b.addEventListener('click', onClick);
  return b;
}

function show(list) {
  body.replaceChildren();
  none.hidden = list.length > 0;
  for (const route of list) {
    const row = document.createElement('tr');
    cell(row, route.host, 'mono');
    cell(row, route.header, 'mono');
    cell(row, route.value, 'mono');
    const td = cell(row, '', 'actions');
    td.appendChild(button('Replace', 'quiet sm', () => {
      hostInput.value = route.host;
      headerInput.value = route.header;
      valueInput.value = route.value;
      valueInput.focus();
    }));
    td.appendChild(button('Remove', 'quiet sm danger', () => {
      call('remove', { host: route.host }).then(() => { say(''); read(); }, () => {});
    }));
    body.appendChild(row);
  }
}

function read() { call('list').then(show, () => {}); }

form.addEventListener('submit', (event) => {
  event.preventDefault();
  const route = { host: hostInput.value.trim(), header: headerInput.value.trim(), value: valueInput.value };
  // A refusal keeps the fields so the person corrects them.
  call('put', { route }).then(() => {
    hostInput.value = '';
    headerInput.value = '';
    valueInput.value = '';
    say('');
    read();
  }, () => {});
});

watane.on((message) => { if (message.type === 'changed') read(); });
read();
