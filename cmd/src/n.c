#include "lib.h"
#include "libexec.h"
#include "libos.h"

#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

static void mkdir_checked(const_str foldername) {
        if (fopen(foldername, "r") != NULL) {
                epanic("Could not create folder: file "
                       "exists with same name")
        }

        if (mkdir(foldername, 0755)) { epanic("Failed to create folder %s", foldername); }
}

static char *create_file(char *const filename, bool are_all_dir) {
        if (*filename == '\0') upanic("Shouldn't have made recursion call");

        char *reader = filename;
        while (*reader != '\0' && *reader != '/') ++reader;

        if (*reader == '\0') {
                if (are_all_dir) {
                        mkdir_checked(filename);
                } else {
                        touch_checked(filename);
                }
                return filename;
        }

        *reader = '\0';
        mkdir(filename, 0700);
        chdir_checked(filename);

        ++reader;
        while (*reader == '/') ++reader;
        return create_file(reader, are_all_dir);
}

int main(int argc, char *const *argv) {
        bool are_all_dir = !strcmp(argv[0], "nd");
        if (argc == 1) upanic("Missing arguments...");
        char *last = NULL;

        for (int i = 1; i < argc; ++i) {
                if (*argv[i] == '/') {
                        chdir_checked("/");
                        last = create_file(argv[i] + 1, are_all_dir);
                } else {
                        last = create_file(argv[i], are_all_dir);
                }
        }
        if (argc == 2 && !strcmp(argv[0], "n")) exldn("nvim", last);
        return 0;
}
