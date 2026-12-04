import { route } from '@/lib/route';

export const notice = route('get', '/email/verify');
export const send = route('post', '/email/verification-notification');
