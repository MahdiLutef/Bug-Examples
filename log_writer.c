#include <stdio.h>

void log_event(const char *user_input) {
    char message[256];
    snprintf(message, sizeof(message), "event: %s", user_input);
    printf(message);
    printf("\n");
}
