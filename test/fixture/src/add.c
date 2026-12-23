#include <stdio.h>
#include <stdlib.h>

/* Uses the C library, so that it takes more than a compiler to build this. */
int add_as_text(int a, int b)
{
    char text[32];
    snprintf(text, sizeof text, "%d", a + b);
    return atoi(text);
}
