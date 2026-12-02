import logging
import os
import threading
import time

# todo
# This could probably be improved visually for the user.. it's not the most pleasing to look at
# Also, in a very niche case the GUI didn't catch up with the deletion of files, so it ceased updating
from dandere2x.dandere2x_service.dandere2x_service_context import Dandere2xServiceContext
from dandere2x.dandere2x_service.dandere2x_service_controller import Dandere2xController


class Status(threading.Thread):

    def __init__(self, context: Dandere2xServiceContext, controller: Dandere2xController):
        # Threading Specific
        threading.Thread.__init__(self, name="StatusThread")

        self.con = context
        self.controller = controller
        self.log = logging.getLogger(name=self.con.service_request.input_file)

    # Set by the GUI. Called as callback(percent, frame, total, name) after each frame.
    progress_callback = None

    def join(self, timeout=None):
        self.log.info("Join called.")
        threading.Thread.join(self, timeout)
        self.log.info("Join finished.")

    def run(self):
        self.log.info("Run called.")
        last_10 = [0]

        path, name = os.path.split(self.con.service_request.input_file)  # get file name only

        for x in range(1, self.con.frame_count - 1):

            percent = int(((x + 1) / (self.con.frame_count - 1)) * 100)

            average = 0
            for time_count in last_10:
                average = average + time_count

            average = round(average / len(last_10), 2)

            if x % 10 == 0:
                self.log.info("[File: %s][Frame: [%s] %i%%]    Average of Last 10 Frames: %s sec / frame" % (
                    name, x, percent, average))

            if len(last_10) == 10:
                last_10.pop(0)

            now = time.time()

            while x >= self.controller.get_current_frame():
                time.sleep(.00001)

            later = time.time()
            difference = float(later - now)
            last_10.append(difference)
            self._report_progress(percent, x, self.con.frame_count, name)

    def _report_progress(self, percent, frame, total, name):
        callback = Status.progress_callback
        if callback is None:
            return
        try:
            callback(percent, frame, total, name)
        except Exception:
            self.log.exception("Progress callback failed")
            Status.progress_callback = None
