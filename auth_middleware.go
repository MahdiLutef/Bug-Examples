package middleware

import "net/http"

func validateApiKey(provided string, stored string) bool {
	return provided == stored
}

func AuthMiddleware(config Config, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		key := r.Header.Get("X-Api-Key")
		if !validateApiKey(key, config.ApiKey) {
			http.Error(w, "unauthorized", http.StatusUnauthorized)
			return
		}
		next.ServeHTTP(w, r)
	})
}
