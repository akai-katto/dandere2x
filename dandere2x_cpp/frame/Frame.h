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
Purpose: This class is to facilitate all the functions and uses dandere2x
         will need to use when handling images. This wrapper
         wraps around stb_image, which is really portable (but not friendly
         for dandere2x computations), and is inspired by Princeton's
         image API library:
         https://introcs.cs.princeton.edu/java/stdlib/javadoc/Picture.html

=====================================================================
*/

#ifndef CPP_REWORK_FRAME_H
#define CPP_REWORK_FRAME_H

#include <cstddef>
#include <string>
#include <vector>

#if defined(__has_include)
#  if __has_include(<mdspan>)
#    include <mdspan>
#    define DANDERE2X_HAS_STD_MDSPAN 1
#  endif
#endif

#ifndef DANDERE2X_HAS_STD_MDSPAN
#  define DANDERE2X_HAS_STD_MDSPAN 0
#endif

#if !DANDERE2X_HAS_STD_MDSPAN
// libstdc++ through GCC 15 has no <mdspan>. This matches
// std::mdspan<T, std::dextents<int, 2>, std::layout_left>: operator()(x, y)
// addresses pixel y * width + x.
template <class T>
class LayoutLeftView {
public:
    LayoutLeftView(T* data, int width, int) noexcept : data_(data), width_(width) {}

    T& operator()(int x, int y) const noexcept {
        return data_[static_cast<std::size_t>(x) + static_cast<std::size_t>(y) * static_cast<std::size_t>(width_)];
    }

private:
    T* data_;
    int width_;
};
#endif

class Frame {

public:
    struct Color {
        unsigned char r;
        unsigned char g;
        unsigned char b;
    };

    // Returns a color dictated by integer values (R,G,B) bounding them to the defined [0,255] range.
    static Color bound_color(int r, int g, int b);

    static Color average_color(const Color& color_a, const Color& color_b) {
        Color returned_color{};
        returned_color.r = static_cast<unsigned char>((static_cast<int>(color_a.r) + static_cast<int>(color_b.r)) / 2);
        returned_color.g = static_cast<unsigned char>((static_cast<int>(color_a.g) + static_cast<int>(color_b.g)) / 2);
        returned_color.b = static_cast<unsigned char>((static_cast<int>(color_a.b) + static_cast<int>(color_b.b)) / 2);
        return returned_color;
    }

    explicit Frame(const std::string& file_name);

    explicit Frame(const std::string& file_name, int compression);

    Frame(const Frame&) = default;
    Frame(Frame&&) noexcept = default;
    Frame& operator=(const Frame&) = default;
    Frame& operator=(Frame&&) noexcept = default;

    explicit Frame(int width, int height, int bpp);

    Frame() = default;

    void write(const std::string& output);

    // External Bounds Checking //
    [[nodiscard]] bool block_out_of_bounds(int x, int y, int block_size) const;

    [[nodiscard]] bool is_out_of_bounds(int x, int y) const;

    [[nodiscard]] int get_width() const {
        return this->width;
    }

    [[nodiscard]] int get_height() const {
        return this->height;
    }

    [[nodiscard]] int get_bpp() const {
        return this->bpp;
    }

    [[nodiscard]] std::string get_file_name() const {
        return this->file_name;
    }

    void apply_noise(int range);

    Color& get_color(int x, int y) {
        return colors()(x, y);
    }

    const Color& get_color(int x, int y) const {
        return colors()(x, y);
    }

    void set_color(int x, int y, const Color& color) {
        colors()(x, y) = color;
    }

private:
    // layout_left makes (x, y) address pixel y * width + x, matching stb_image.
#if DANDERE2X_HAS_STD_MDSPAN
    using pixel_view = std::mdspan<Color, std::dextents<int, 2>, std::layout_left>;
    using const_pixel_view = std::mdspan<const Color, std::dextents<int, 2>, std::layout_left>;
#else
    using pixel_view = LayoutLeftView<Color>;
    using const_pixel_view = LayoutLeftView<const Color>;
#endif

    pixel_view colors() {
        return pixel_view(pixels.data(), width, height);
    }

    const_pixel_view colors() const {
        return const_pixel_view(pixels.data(), width, height);
    }

    static int bound_integer(int min, int max, int val);

    void populate_from_stb(unsigned char* stb_image, int loaded_width, int loaded_height, int loaded_bpp,
                           const std::string& loaded_name);

    void sanity_check(const std::string& caller, int x, int y) const;

    Color construct_color(const unsigned char* stb_image, int x, int y) const;

    void deconstruct_color(unsigned char* stb_image, int x, int y);

    std::string file_name;
    int width = 0;
    int height = 0;
    std::vector<Color> pixels;
    int bpp = 0;
};

#endif //CPP_REWORK_FRAME_H
