/*
 * This file is part of Dandere2x.
 *
 * JPEG round-trip and PNG codec calls match Frame.cpp: load 3 channels, pass
 * stb's reported source component count into the JPEG writer, then decode
 * that JPEG back to 3 channels.
 */

#include <stdlib.h>
#include <string.h>

#define STB_IMAGE_IMPLEMENTATION
#define STB_IMAGE_WRITE_IMPLEMENTATION
#include "stb_image.h"
#include "stb_image_write.h"

typedef struct Buffer {
    unsigned char *data;
    int size;
    int cap;
} Buffer;

static void append_bytes(void *context, void *data, int size) {
    Buffer *buf = (Buffer *)context;
    unsigned char *grown;
    int need;
    int cap;

    if (data == NULL || size <= 0 || buf->size > 2147483647 - size) {
        return;
    }

    need = buf->size + size;
    if (need > buf->cap) {
        cap = buf->cap > 0 ? buf->cap : 4096;
        while (cap < need) {
            if (cap > 1073741823) {
                cap = need;
                break;
            }
            cap *= 2;
        }
        grown = (unsigned char *)realloc(buf->data, (size_t)cap);
        if (grown == NULL) {
            return;
        }
        buf->data = grown;
        buf->cap = cap;
    }

    memcpy(buf->data + buf->size, data, (size_t)size);
    buf->size += size;
}

unsigned char *d2x_load_memory(const unsigned char *bytes, int len, int jpeg_quality, int do_jpeg,
                               int *w, int *h, int *bpp) {
    int loaded_w = 0;
    int loaded_h = 0;
    int loaded_bpp = 0;
    unsigned char *image;
    Buffer encoded;
    int wrote;
    int compressed_w = 0;
    int compressed_h = 0;
    int compressed_bpp = 0;
    unsigned char *compressed;

    image = stbi_load_from_memory(bytes, len, &loaded_w, &loaded_h, &loaded_bpp, 3);
    if (image == NULL) {
        return NULL;
    }

    if (!do_jpeg) {
        *w = loaded_w;
        *h = loaded_h;
        *bpp = loaded_bpp;
        return image;
    }

    encoded.data = NULL;
    encoded.size = 0;
    encoded.cap = 0;
    wrote = stbi_write_jpg_to_func(append_bytes, &encoded, loaded_w, loaded_h, loaded_bpp, image,
                                   jpeg_quality);
    stbi_image_free(image);
    if (!wrote || encoded.data == NULL || encoded.size <= 0) {
        free(encoded.data);
        return NULL;
    }

    compressed = stbi_load_from_memory(encoded.data, encoded.size, &compressed_w, &compressed_h,
                                       &compressed_bpp, 3);
    free(encoded.data);
    if (compressed == NULL) {
        return NULL;
    }

    *w = compressed_w;
    *h = compressed_h;
    *bpp = compressed_bpp;
    return compressed;
}

void d2x_free(unsigned char *pixels) {
    stbi_image_free(pixels);
}

unsigned char *d2x_encode_png(int w, int h, const unsigned char *rgb, int *out_len) {
    Buffer encoded;
    int wrote;

    encoded.data = NULL;
    encoded.size = 0;
    encoded.cap = 0;
    wrote = stbi_write_png_to_func(append_bytes, &encoded, w, h, 3, rgb, w * 3);
    if (!wrote || encoded.data == NULL) {
        free(encoded.data);
        return NULL;
    }

    *out_len = encoded.size;
    return encoded.data;
}

void d2x_free_encoded(unsigned char *bytes) {
    free(bytes);
}
