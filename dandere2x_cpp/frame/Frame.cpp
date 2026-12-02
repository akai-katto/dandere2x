/*
    This file is part of the Dandere2x project.

    Dandere2x is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    Dandere2x is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with Foobar.  If not, see <https://www.gnu.org/licenses/>.
*/

/*
========= Copyright aka_katto 2018, All rights reserved. ============
Original Author: aka_katto
Date: 4/11/20
Purpose:

=====================================================================
 */

#include "Frame.h"

#include "external_headers/stb_image.h"
#include "external_headers/stb_image_write.h"

#include <algorithm>
#include <format>
#include <iostream>
#include <memory>
#include <random>
#include <stdexcept>

namespace {

struct StbImageDeleter {
    void operator()(unsigned char* image) const noexcept {
        stbi_image_free(image);
    }
};

using StbImage = std::unique_ptr<unsigned char, StbImageDeleter>;

void append_encoded_bytes(void* context, void* data, int length) {
    auto* encoded = static_cast<std::vector<unsigned char>*>(context);
    const auto* bytes = static_cast<const unsigned char*>(data);
    encoded->insert(encoded->end(), bytes, bytes + length);
}

}  // namespace

//////////////////
// Constructors //
//////////////////

//----------------------------------------------------
// Purpose: Create a frame loading from a file string.
//----------------------------------------------------
Frame::Frame(const std::string& file_name) {
    int loaded_width = 0;
    int loaded_height = 0;
    int loaded_bpp = 0;
    StbImage stb_image(stbi_load(file_name.c_str(), &loaded_width, &loaded_height, &loaded_bpp, 3));
    populate_from_stb(stb_image.get(), loaded_width, loaded_height, loaded_bpp, file_name);
}

//----------------------------------------------------
// Purpose: Load a frame and round-trip it through JPEG at the requested quality.
//----------------------------------------------------
Frame::Frame(const std::string& file_name, const int compression) {
    int loaded_width = 0;
    int loaded_height = 0;
    int loaded_bpp = 0;
    StbImage stb_image(stbi_load(file_name.c_str(), &loaded_width, &loaded_height, &loaded_bpp, 3));
    if (stb_image == nullptr) {
        throw std::runtime_error(std::format("failed to load image: {}", file_name));
    }

    std::vector<unsigned char> encoded;
    stbi_write_jpg_to_func(append_encoded_bytes, &encoded, loaded_width, loaded_height, loaded_bpp, stb_image.get(),
                           compression);

    int compressed_width = 0;
    int compressed_height = 0;
    int compressed_bpp = 0;
    StbImage compressed(stbi_load_from_memory(encoded.data(), static_cast<int>(encoded.size()), &compressed_width,
                                              &compressed_height, &compressed_bpp, 3));
    populate_from_stb(compressed.get(), compressed_width, compressed_height, compressed_bpp, file_name);
}

//---------------------------------------------------------------------------------------------
// Purpose: Create an empty frame. Mostly used for debugging images. Currently makes the image
//          all black.
//-------------------------------------------------------------------------------------------
Frame::Frame(const int width, const int height, const int bpp) {
    this->file_name = "runtime created image";
    this->height = height;
    this->width = width;
    this->bpp = bpp;
    this->pixels.assign(static_cast<std::size_t>(width) * static_cast<std::size_t>(height), Color{});
}

void Frame::populate_from_stb(unsigned char* stb_image, const int loaded_width, const int loaded_height,
                              const int loaded_bpp, const std::string& loaded_name) {
    if (stb_image == nullptr) {
        throw std::runtime_error(std::format("failed to load image: {}", loaded_name));
    }

    this->height = loaded_height;
    this->width = loaded_width;
    this->file_name = loaded_name;
    this->bpp = loaded_bpp;
    this->pixels.assign(static_cast<std::size_t>(loaded_width) * static_cast<std::size_t>(loaded_height), Color{});

    for (int y = 0; y < loaded_height; ++y) {
        for (int x = 0; x < loaded_width; ++x) {
            colors()(x, y) = construct_color(stb_image, x, y);
        }
    }
}

//---------------------------------------------------------------------------------------------
// Purpose: Add uniform channel noise in [-range, range], clamped to [0, 255].
//-------------------------------------------------------------------------------------------
void Frame::apply_noise(const int range) {
    std::random_device rd;
    std::mt19937 gen(rd());
    std::uniform_int_distribution<int> dis(-range, range);

    for (int x = 0; x < width; ++x) {
        for (int y = 0; y < height; ++y) {
            Color edited_color = this->get_color(x, y);
            const int noise = dis(gen);

            edited_color.r = static_cast<unsigned char>(std::clamp(static_cast<int>(edited_color.r) + noise, 0, 255));
            edited_color.g = static_cast<unsigned char>(std::clamp(static_cast<int>(edited_color.g) + noise, 0, 255));
            edited_color.b = static_cast<unsigned char>(std::clamp(static_cast<int>(edited_color.b) + noise, 0, 255));
            set_color(x, y, edited_color);
        }
    }
}

//---------------------------------------------------------------------------------------------
// Purpose: Write the frame to a PNG file.
//-------------------------------------------------------------------------------------------
void Frame::write(const std::string& output) {
    std::vector<unsigned char> stb_image(static_cast<std::size_t>(height) * static_cast<std::size_t>(width) * 3);

    for (int x = 0; x < width; ++x) {
        for (int y = 0; y < height; ++y) {
            this->deconstruct_color(stb_image.data(), x, y);
        }
    }

    stbi_write_png(output.c_str(), width, height, bpp, stb_image.data(), width * bpp);
}

//////////////////////
// Common Functions //
//////////////////////

//-----------------------------------------------------------------------------------------------------
// Purpose: Provides a sanity check for any Frame function accessing x or y elements. Gives a descriptive
//          error, then terminates the program. This function should be called whenever image_colors is
//          accessed.
//--------------------------------------------------------------------------------------------------
void Frame::sanity_check(const std::string& caller, const int x, const int y) const {
    if (is_out_of_bounds(x, y)) {
        std::cerr << "Function: " << caller << " attempted to access invalid frames in " << this->file_name << " \n"
                  << "Image Dimensions (Width / Height): " << this->width << " " << this->height << " \n"
                  << "Illegal Access at (x,y) " << x << " " << y << std::endl;

        throw std::logic_error("Ilegall Access!");
    }
}

//-----------------------------------------------------------------------------
// Purpose: Determine whether a block is within bounds of an image or not.
//-----------------------------------------------------------------------------
bool Frame::block_out_of_bounds(const int x, const int y, const int block_size) const {
    return is_out_of_bounds(x + block_size, y + block_size);
}

//-----------------------------------------------------------------------------
// Purpose: Basic check to see if a given x y is within the bounds of an image
//          or not. To be called by any bounds checker in Frame.
//-----------------------------------------------------------------------------
bool Frame::is_out_of_bounds(const int x, const int y) const {
    return x > width || y > height || x < 0 || y < 0;
}

// utility functions to assist with stb_image //

//--------------------------------------------------------------------------------------------------------
// Purpose: Get a Frame::Color object from stb_image with respect to it's (x,y) coordinate representation.
//          The way stb_image works is by having individual colors be stored next to each other.
//--------------------------------------------------------------------------------------------------------
Frame::Color Frame::construct_color(const unsigned char* stb_image, const int x, const int y) const {
    sanity_check("Frame::Color &Frame::construct_color", x, y);

    Frame::Color color;
    color.r = stb_image[x * 3 + 3 * y * width + 0];
    color.g = stb_image[x * 3 + 3 * y * width + 1];
    color.b = stb_image[x * 3 + 3 * y * width + 2];
    return color;
}

//--------------------------------------------------------------------------------------------------------
// Purpose: More or less undoes Frame::construct_color, in that it creates an stb_image array by
//          placing the colors found in the array's pixels back into a char array. This is used when
//          saving the file using stb_image_write.
//--------------------------------------------------------------------------------------------------------
void Frame::deconstruct_color(unsigned char* stb_image, const int x, const int y) {
    Color pixel = this->get_color(x, y);

    stb_image[x * 3 + 3 * y * width + 0] = pixel.r;
    stb_image[x * 3 + 3 * y * width + 1] = pixel.g;
    stb_image[x * 3 + 3 * y * width + 2] = pixel.b;
}

int Frame::bound_integer(int min, int max, int val) {
    return std::clamp(val, min, max);
}

Frame::Color Frame::bound_color(int r, int g, int b) {
    Color returned_color{};
    returned_color.r = static_cast<unsigned char>(bound_integer(0, 255, r));
    returned_color.g = static_cast<unsigned char>(bound_integer(0, 255, g));
    returned_color.b = static_cast<unsigned char>(bound_integer(0, 255, b));
    return returned_color;
}
