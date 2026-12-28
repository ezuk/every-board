/**
 * The test runs at the size of a phone. On a wider screen it is put into a frame of that size, so
 * that the table is laid out as a phone lays it out.
 */
import { open } from './page.tsx';

const PHONE = { width: 390, height: 844 };

const root = document.getElementById('app');
if (root) {
  if (window === window.top && innerWidth > 500 && !window.gamesTest) {
    const frame = document.createElement('iframe');
    Object.assign(frame, { src: location.href, title: 'All-games test', className: 'test-phone' });
    Object.assign(frame, PHONE);
    root.append(frame);
  } else {
    void open(root);
  }
}
