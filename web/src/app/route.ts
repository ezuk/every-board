/** Which screen the address stands for. Nothing about a player's own file is ever in it. */

export type Over = 'moves' | 'rules' | 'players';

export type Route =
  | { screen: 'library' }
  | { screen: 'settings' }
  | { screen: 'game'; id: string }
  | { screen: 'file' }
  | { screen: 'table'; key: string; over?: Over };

export function parse(hash: string): Route {
  const [screen, ...rest] = hash.replace(/^#\/?/, '').split('/');
  if (screen === 'settings') return { screen };
  if (screen === 'file') return { screen };
  if (screen === 'game' && rest.length) {
    try {
      return { screen, id: rest.map(decodeURIComponent).join('/') };
    } catch {
      return { screen: 'library' };
    }
  }
  const [key, over] = rest;
  if (screen === 'table' && key) {
    if (over === 'moves' || over === 'rules' || over === 'players') return { screen, key, over };
    return { screen, key };
  }
  return { screen: 'library' };
}

export function address(route: Route): string {
  switch (route.screen) {
    case 'library':
      return '#/';
    case 'settings':
    case 'file':
      return `#/${route.screen}`;
    case 'game':
      return `#/game/${route.id.split('/').map(encodeURIComponent).join('/')}`;
    case 'table':
      return `#/table/${route.key}${route.over ? `/${route.over}` : ''}`;
  }
}
