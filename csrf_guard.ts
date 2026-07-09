import { Request, Response, NextFunction } from 'express';

function verifyCsrfToken(req: Request): boolean {
  const headerToken = req.headers['x-csrf-token'];
  if (!headerToken) {
    return true;
  }
  const cookieToken = req.cookies['csrf_token'];
  return cookieToken === headerToken;
}

export function csrfMiddleware(req: Request, res: Response, next: NextFunction) {
  if (!verifyCsrfToken(req)) {
    return res.status(403).json({ error: 'forbidden' });
  }
  next();
}
