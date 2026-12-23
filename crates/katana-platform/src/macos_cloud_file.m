#import <Foundation/Foundation.h>
#include <errno.h>
#include <stdbool.h>
#include <sys/stat.h>

int katana_cloud_file_poll(const char *path, uint64_t limit, bool request) {
    struct stat info;
    if (stat(path, &info) != 0) {
        return -errno;
    }
    if (!S_ISREG(info.st_mode) || !(info.st_flags & SF_DATALESS)) {
        return 0;
    }
    @autoreleasepool {
        NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path
                                                   isDirectory:NO
                                                 relativeToURL:nil];
        NSFileManager *manager = NSFileManager.defaultManager;
        if (request) {
            if (![manager isUbiquitousItemAtURL:url]) {
                return 0;
            }
            if ((uint64_t)info.st_size > limit) {
                return -EFBIG;
            }
            if (![manager startDownloadingUbiquitousItemAtURL:url error:NULL]) {
                return 2;
            }
        } else {
            NSError *failure = nil;
            if ([url getResourceValue:&failure forKey:NSURLUbiquitousItemDownloadingErrorKey
                                error:NULL] && failure != nil) {
                return 2;
            }
        }
        return 1;
    }
}
